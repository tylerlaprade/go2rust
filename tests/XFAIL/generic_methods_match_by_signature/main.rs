#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
include!("__go2rust_helpers.rs");
use go2rust_stdlib_stubs::*;
mod same_names;
use same_names::*;

use std::collections::BTreeMap;
use std::fmt::{Formatter};

#[derive(Debug, Clone)]
pub struct mine {
    pub v: Arc<GoCell<Option<i64>>>,
}

impl mine {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.v.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            v: __go_clone_0_0,
        }
    }
}


impl Default for mine {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            v: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for mine {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.v.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for mine {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.v.lock().unwrap().as_ref().cloned() }; let __right = { other.v.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}
impl GoComparable for mine {
    fn go_eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
    fn go_hash(&self, seed: usize) -> usize {
        let mut __hasher = std::collections::hash_map::DefaultHasher::new();
        std::hash::Hash::hash(&seed, &mut __hasher);
        std::hash::Hash::hash(&(self as *const Self as usize), &mut __hasher);
        std::hash::Hasher::finish(&__hasher) as usize
    }
}


pub trait named: std::fmt::Display + Any {
    fn __go_clone_box_named(&self) -> Box<dyn named + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_named(&self, other: &(dyn named + Send + Sync)) -> bool;
    fn name(&self) -> Arc<GoCell<Option<String>>>;
}

impl Clone for Box<dyn named + Send + Sync> {
    fn clone(&self) -> Self {
        named::__go_clone_box_named(self.as_ref())
    }
}

#[derive(Default)]
pub struct r#box<T: Any + Send + Sync + 'static> {
    pub v: T,
}

impl<T: Any + GoTypeParamFieldClone + Send + Sync + 'static> r#box<T> {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = <T as GoTypeParamFieldClone>::go_type_param_field_clone(&self.v);
        Self {
            v: __go_clone_0_0,
        }
    }
}

impl<T: Any + Send + Sync + 'static> Clone for r#box<T> {
    fn clone(&self) -> Self {
        Self {
            v: self.v.clone(),
        }
    }
}

impl<T: Any + Send + Sync + 'static> std::fmt::Display for r#box<T> where T: std::fmt::Display {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.v.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Default)]
pub struct pair<K: Any + GoComparable + Send + Sync + 'static, V: Any + Send + Sync + 'static> {
    pub k: Arc<GoCell<Option<K>>>,
    pub v: Arc<GoCell<Option<V>>>,
}

impl<K: Any + GoComparable + GoTypeParamFieldClone + Send + Sync + 'static, V: Any + GoTypeParamFieldClone + Send + Sync + 'static> pair<K, V> {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = <K as GoTypeParamFieldClone>::go_type_param_field_clone(&self.k);
        let __go_clone_1_0 = <V as GoTypeParamFieldClone>::go_type_param_field_clone(&self.v);
        Self {
            k: __go_clone_0_0,
            v: __go_clone_1_0,
        }
    }
}

impl<K: Any + GoComparable + Send + Sync + 'static, V: Any + Send + Sync + 'static> Clone for pair<K, V> {
    fn clone(&self) -> Self {
        Self {
            k: self.k.clone(),
            v: self.v.clone(),
        }
    }
}

impl<K: Any + GoComparable + Send + Sync + 'static, V: Any + Send + Sync + 'static> std::fmt::Display for pair<K, V> where K: std::fmt::Display, V: std::fmt::Display {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.k.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.v.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Debug, Clone)]
pub struct holds {
    pub r#box: Arc<GoCell<Option<r#box<String>>>>,
}

impl holds {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.r#box.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        Self {
            r#box: __go_clone_0_0,
        }
    }
}


impl Default for holds {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(Default::default())));
        Self {
            r#box: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for holds {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.r#box.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


pub struct holdsOf<T: Any + Send + Sync + 'static> {
    pub r#box: Arc<GoCell<Option<r#box<T>>>>,
    pub n: Arc<GoCell<Option<i64>>>,
}

impl<T: Any + Send + Sync + 'static> holdsOf<T> {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.r#box.clone();
        let __go_clone_1_0 = { let __guard = self.n.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            r#box: __go_clone_0_0,
            n: __go_clone_1_0,
        }
    }
}

impl<T: Any + Send + Sync + 'static> Clone for holdsOf<T> {
    fn clone(&self) -> Self {
        Self {
            r#box: self.r#box.clone(),
            n: self.n.clone(),
        }
    }
}


impl<T: Any + Send + Sync + 'static> Default for holdsOf<T> {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(None));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            r#box: __go_default_0_0,
            n: __go_default_1_0,
        }
    }
}

impl<T: Any + Send + Sync + 'static> std::fmt::Display for holdsOf<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", { let __guard = self.r#box.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        let __go_fmt_1 = format!("{}", (*self.n.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Default)]
pub struct failing<T: Any + Send + Sync + 'static> {
    pub v: T,
}

impl<T: Any + GoTypeParamFieldClone + Send + Sync + 'static> failing<T> {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = <T as GoTypeParamFieldClone>::go_type_param_field_clone(&self.v);
        Self {
            v: __go_clone_0_0,
        }
    }
}

impl<T: Any + Send + Sync + 'static> Clone for failing<T> {
    fn clone(&self) -> Self {
        Self {
            v: self.v.clone(),
        }
    }
}

impl<T: Any + Send + Sync + 'static> std::fmt::Display for failing<T> where T: std::fmt::Display {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.v.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


pub trait loader: std::fmt::Display + Any {
    fn __go_clone_box_loader(&self) -> Box<dyn loader + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_loader(&self, other: &(dyn loader + Send + Sync)) -> bool;
    fn load(&self) -> Arc<GoCell<Option<T>>>;
}

impl Clone for Box<dyn loader + Send + Sync> {
    fn clone(&self) -> Self {
        loader::__go_clone_box_loader(self.as_ref())
    }
}

pub trait ptrLoader: std::fmt::Display + Any {
    fn __go_clone_box_ptr_loader(&self) -> Box<dyn ptrLoader + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_ptr_loader(&self, other: &(dyn ptrLoader + Send + Sync)) -> bool;
    fn load(&self) -> Arc<GoCell<Option<T>>>;
}

impl Clone for Box<dyn ptrLoader + Send + Sync> {
    fn clone(&self) -> Self {
        ptrLoader::__go_clone_box_ptr_loader(self.as_ref())
    }
}

pub trait mapper: std::fmt::Display + Any {
    fn __go_clone_box_mapper(&self) -> Box<dyn mapper + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_mapper(&self, other: &(dyn mapper + Send + Sync)) -> bool;
    fn map(&self, __arg0: Arc<GoCell<Option<Arc<dyn Fn(T) -> T + Send + Sync>>>>) -> Arc<GoCell<Option<T>>>;
}

impl Clone for Box<dyn mapper + Send + Sync> {
    fn clone(&self) -> Self {
        mapper::__go_clone_box_mapper(self.as_ref())
    }
}

pub trait loadString: std::fmt::Display + Any {
    fn __go_clone_box_load_string(&self) -> Box<dyn loadString + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_load_string(&self, other: &(dyn loadString + Send + Sync)) -> bool;
    fn load(&self) -> Arc<GoCell<Option<String>>>;
}

impl Clone for Box<dyn loadString + Send + Sync> {
    fn clone(&self) -> Self {
        loadString::__go_clone_box_load_string(self.as_ref())
    }
}

pub trait loadInt: std::fmt::Display + Any {
    fn __go_clone_box_load_int(&self) -> Box<dyn loadInt + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_load_int(&self, other: &(dyn loadInt + Send + Sync)) -> bool;
    fn load(&self) -> i64;
}

impl Clone for Box<dyn loadInt + Send + Sync> {
    fn clone(&self) -> Self {
        loadInt::__go_clone_box_load_int(self.as_ref())
    }
}

pub trait AnonymousInterface1: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface1(&self, other: &(dyn AnonymousInterface1 + Send + Sync)) -> bool;
    fn load(&self) -> Arc<GoCell<Option<Vec<i64>>>>;
}

impl Clone for Box<dyn AnonymousInterface1 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface1::__go_clone_box_anonymous_interface1(self.as_ref())
    }
}

pub trait AnonymousInterface2: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface2(&self) -> Box<dyn AnonymousInterface2 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface2(&self, other: &(dyn AnonymousInterface2 + Send + Sync)) -> bool;
    fn all(&self) -> Arc<GoCell<Option<Vec<i64>>>>;
}

impl Clone for Box<dyn AnonymousInterface2 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface2::__go_clone_box_anonymous_interface2(self.as_ref())
    }
}

pub trait AnonymousInterface3: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface3(&self) -> Box<dyn AnonymousInterface3 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface3(&self, other: &(dyn AnonymousInterface3 + Send + Sync)) -> bool;
    fn all(&self) -> Arc<GoCell<Option<Vec<String>>>>;
}

impl Clone for Box<dyn AnonymousInterface3 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface3::__go_clone_box_anonymous_interface3(self.as_ref())
    }
}

pub trait AnonymousInterface4: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface4(&self) -> Box<dyn AnonymousInterface4 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface4(&self, other: &(dyn AnonymousInterface4 + Send + Sync)) -> bool;
    fn all(&self) -> Arc<GoCell<Option<Vec<u64>>>>;
}

impl Clone for Box<dyn AnonymousInterface4 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface4::__go_clone_box_anonymous_interface4(self.as_ref())
    }
}

pub trait AnonymousInterface5: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface5(&self) -> Box<dyn AnonymousInterface5 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface5(&self, other: &(dyn AnonymousInterface5 + Send + Sync)) -> bool;
    fn store(&mut self, __arg0: Arc<GoCell<Option<i64>>>);
}

impl Clone for Box<dyn AnonymousInterface5 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface5::__go_clone_box_anonymous_interface5(self.as_ref())
    }
}

pub trait AnonymousInterface6: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface6(&self) -> Box<dyn AnonymousInterface6 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface6(&self, other: &(dyn AnonymousInterface6 + Send + Sync)) -> bool;
    fn store(&mut self, __arg0: Arc<GoCell<Option<String>>>);
}

impl Clone for Box<dyn AnonymousInterface6 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface6::__go_clone_box_anonymous_interface6(self.as_ref())
    }
}

pub trait AnonymousInterface7: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface7(&self) -> Box<dyn AnonymousInterface7 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface7(&self, other: &(dyn AnonymousInterface7 + Send + Sync)) -> bool;
    fn store(&mut self, __arg0: Arc<GoCell<Option<i64>>>) -> i64;
}

impl Clone for Box<dyn AnonymousInterface7 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface7::__go_clone_box_anonymous_interface7(self.as_ref())
    }
}

pub trait AnonymousInterface8: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface8(&self) -> Box<dyn AnonymousInterface8 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface8(&self, other: &(dyn AnonymousInterface8 + Send + Sync)) -> bool;
    fn map(&self, __arg0: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>>>>) -> i64;
}

impl Clone for Box<dyn AnonymousInterface8 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface8::__go_clone_box_anonymous_interface8(self.as_ref())
    }
}

pub trait AnonymousInterface9: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface9(&self) -> Box<dyn AnonymousInterface9 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface9(&self, other: &(dyn AnonymousInterface9 + Send + Sync)) -> bool;
    fn map(&self, __arg0: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>>>>) -> i64;
}

impl Clone for Box<dyn AnonymousInterface9 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface9::__go_clone_box_anonymous_interface9(self.as_ref())
    }
}

pub trait AnonymousInterface10: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface10(&self) -> Box<dyn AnonymousInterface10 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface10(&self, other: &(dyn AnonymousInterface10 + Send + Sync)) -> bool;
    fn map(&self, __arg0: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>>>>) -> i64;
}

impl Clone for Box<dyn AnonymousInterface10 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface10::__go_clone_box_anonymous_interface10(self.as_ref())
    }
}

pub trait AnonymousInterface11: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface11(&self) -> Box<dyn AnonymousInterface11 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface11(&self, other: &(dyn AnonymousInterface11 + Send + Sync)) -> bool;
    fn keep(&self, __arg0: Arc<GoCell<Option<i64>>>, __arg1: Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>, __arg2: GoChannel<i64>, __arg3: Arc<GoCell<Option<[i64; 3]>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>);
}

impl Clone for Box<dyn AnonymousInterface11 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface11::__go_clone_box_anonymous_interface11(self.as_ref())
    }
}

pub trait AnonymousInterface12: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface12(&self) -> Box<dyn AnonymousInterface12 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface12(&self, other: &(dyn AnonymousInterface12 + Send + Sync)) -> bool;
    fn keep(&self, __arg0: Arc<GoCell<Option<i64>>>, __arg1: Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>, __arg2: GoChannel<i64>, __arg3: Arc<GoCell<Option<[i64; 3]>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>);
}

impl Clone for Box<dyn AnonymousInterface12 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface12::__go_clone_box_anonymous_interface12(self.as_ref())
    }
}

pub trait AnonymousInterface13: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface13(&self) -> Box<dyn AnonymousInterface13 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface13(&self, other: &(dyn AnonymousInterface13 + Send + Sync)) -> bool;
    fn keep(&self, __arg0: Arc<GoCell<Option<i64>>>, __arg1: Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>, __arg2: GoChannel<i64>, __arg3: Arc<GoCell<Option<[i64; 4]>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>);
}

impl Clone for Box<dyn AnonymousInterface13 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface13::__go_clone_box_anonymous_interface13(self.as_ref())
    }
}

pub trait AnonymousInterface14: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface14(&self) -> Box<dyn AnonymousInterface14 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface14(&self, other: &(dyn AnonymousInterface14 + Send + Sync)) -> bool;
    fn keep(&self, __arg0: Arc<GoCell<Option<i64>>>, __arg1: Arc<GoCell<Option<BTreeMap<i64, Arc<GoCell<Option<i64>>>>>>>, __arg2: GoChannel<i64>, __arg3: Arc<GoCell<Option<[i64; 3]>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>);
}

impl Clone for Box<dyn AnonymousInterface14 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface14::__go_clone_box_anonymous_interface14(self.as_ref())
    }
}

pub trait AnonymousInterface15: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface15(&self) -> Box<dyn AnonymousInterface15 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface15(&self, other: &(dyn AnonymousInterface15 + Send + Sync)) -> bool;
    fn many(&self, __arg0: Arc<GoCell<Option<Vec<i64>>>>) -> i64;
}

impl Clone for Box<dyn AnonymousInterface15 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface15::__go_clone_box_anonymous_interface15(self.as_ref())
    }
}

pub trait AnonymousInterface16: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface16(&self) -> Box<dyn AnonymousInterface16 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface16(&self, other: &(dyn AnonymousInterface16 + Send + Sync)) -> bool;
    fn many(&self, __arg0: Arc<GoCell<Option<Vec<i64>>>>) -> i64;
}

impl Clone for Box<dyn AnonymousInterface16 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface16::__go_clone_box_anonymous_interface16(self.as_ref())
    }
}

pub trait AnonymousInterface17: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface17(&self) -> Box<dyn AnonymousInterface17 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface17(&self, other: &(dyn AnonymousInterface17 + Send + Sync)) -> bool;
    fn many(&self, __arg0: Arc<GoCell<Option<Vec<String>>>>) -> i64;
}

impl Clone for Box<dyn AnonymousInterface17 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface17::__go_clone_box_anonymous_interface17(self.as_ref())
    }
}

pub trait AnonymousInterface18: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface18(&self) -> Box<dyn AnonymousInterface18 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface18(&self, other: &(dyn AnonymousInterface18 + Send + Sync)) -> bool;
    fn self_(&self) -> Arc<GoCell<Option<r#box<i64>>>>;
}

impl Clone for Box<dyn AnonymousInterface18 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface18::__go_clone_box_anonymous_interface18(self.as_ref())
    }
}

pub trait AnonymousInterface19: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface19(&self) -> Box<dyn AnonymousInterface19 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface19(&self, other: &(dyn AnonymousInterface19 + Send + Sync)) -> bool;
    fn self_(&self) -> Arc<GoCell<Option<r#box<String>>>>;
}

impl Clone for Box<dyn AnonymousInterface19 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface19::__go_clone_box_anonymous_interface19(self.as_ref())
    }
}

pub trait AnonymousInterface20: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface20(&self) -> Box<dyn AnonymousInterface20 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface20(&self, other: &(dyn AnonymousInterface20 + Send + Sync)) -> bool;
    fn self_(&self) -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>;
}

impl Clone for Box<dyn AnonymousInterface20 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface20::__go_clone_box_anonymous_interface20(self.as_ref())
    }
}

pub trait AnonymousInterface21: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface21(&self) -> Box<dyn AnonymousInterface21 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface21(&self, other: &(dyn AnonymousInterface21 + Send + Sync)) -> bool;
    fn nest(&self) -> Arc<GoCell<Option<pair<String, Vec<i64>>>>>;
}

impl Clone for Box<dyn AnonymousInterface21 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface21::__go_clone_box_anonymous_interface21(self.as_ref())
    }
}

pub trait AnonymousInterface22: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface22(&self) -> Box<dyn AnonymousInterface22 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface22(&self, other: &(dyn AnonymousInterface22 + Send + Sync)) -> bool;
    fn nest(&self) -> Arc<GoCell<Option<pair<String, Vec<String>>>>>;
}

impl Clone for Box<dyn AnonymousInterface22 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface22::__go_clone_box_anonymous_interface22(self.as_ref())
    }
}

pub trait AnonymousInterface23: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface23(&self) -> Box<dyn AnonymousInterface23 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface23(&self, other: &(dyn AnonymousInterface23 + Send + Sync)) -> bool;
    fn nest(&self) -> Arc<GoCell<Option<pair<String, i64>>>>;
}

impl Clone for Box<dyn AnonymousInterface23 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface23::__go_clone_box_anonymous_interface23(self.as_ref())
    }
}

pub trait AnonymousInterface24: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface24(&self) -> Box<dyn AnonymousInterface24 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface24(&self, other: &(dyn AnonymousInterface24 + Send + Sync)) -> bool;
    fn any(&self, __arg0: Arc<GoCell<Option<Unknown>>>) -> i64;
}

impl Clone for Box<dyn AnonymousInterface24 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface24::__go_clone_box_anonymous_interface24(self.as_ref())
    }
}

pub trait AnonymousInterface25: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface25(&self) -> Box<dyn AnonymousInterface25 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface25(&self, other: &(dyn AnonymousInterface25 + Send + Sync)) -> bool;
    fn any(&self, __arg0: Arc<GoCell<Option<Box<dyn loadInt + Send + Sync>>>>) -> i64;
}

impl Clone for Box<dyn AnonymousInterface25 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface25::__go_clone_box_anonymous_interface25(self.as_ref())
    }
}

pub trait AnonymousInterface26: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface26(&self) -> Box<dyn AnonymousInterface26 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface26(&self, other: &(dyn AnonymousInterface26 + Send + Sync)) -> bool;
    fn any(&self, __arg0: Arc<GoCell<Option<Unknown>>>) -> i64;
}

impl Clone for Box<dyn AnonymousInterface26 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface26::__go_clone_box_anonymous_interface26(self.as_ref())
    }
}

pub trait AnonymousInterface27: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface27(&self) -> Box<dyn AnonymousInterface27 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface27(&self, other: &(dyn AnonymousInterface27 + Send + Sync)) -> bool;
    fn any(&self, __arg0: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> i64;
}

impl Clone for Box<dyn AnonymousInterface27 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface27::__go_clone_box_anonymous_interface27(self.as_ref())
    }
}

pub trait AnonymousInterface28: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface28(&self) -> Box<dyn AnonymousInterface28 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface28(&self, other: &(dyn AnonymousInterface28 + Send + Sync)) -> bool;
    fn str(&self, __arg0: Arc<GoCell<Option<AnonymousStruct4>>>) -> i64;
}

impl Clone for Box<dyn AnonymousInterface28 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface28::__go_clone_box_anonymous_interface28(self.as_ref())
    }
}

pub trait AnonymousInterface29: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface29(&self) -> Box<dyn AnonymousInterface29 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface29(&self, other: &(dyn AnonymousInterface29 + Send + Sync)) -> bool;
    fn str(&self, __arg0: Arc<GoCell<Option<AnonymousStruct4>>>) -> i64;
}

impl Clone for Box<dyn AnonymousInterface29 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface29::__go_clone_box_anonymous_interface29(self.as_ref())
    }
}

pub trait AnonymousInterface30: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface30(&self) -> Box<dyn AnonymousInterface30 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface30(&self, other: &(dyn AnonymousInterface30 + Send + Sync)) -> bool;
    fn str(&self, __arg0: Arc<GoCell<Option<AnonymousStruct5>>>) -> i64;
}

impl Clone for Box<dyn AnonymousInterface30 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface30::__go_clone_box_anonymous_interface30(self.as_ref())
    }
}

pub trait AnonymousInterface31: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface31(&self) -> Box<dyn AnonymousInterface31 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface31(&self, other: &(dyn AnonymousInterface31 + Send + Sync)) -> bool;
    fn key(&self) -> Arc<GoCell<Option<String>>>;
    fn value(&self) -> i64;
}

impl Clone for Box<dyn AnonymousInterface31 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface31::__go_clone_box_anonymous_interface31(self.as_ref())
    }
}

#[derive(Clone)]
pub struct AnonymousInterface31AsAnonymousInterface39(pub Box<dyn AnonymousInterface31 + Send + Sync>);

impl std::fmt::Display for AnonymousInterface31AsAnonymousInterface39 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        std::fmt::Display::fmt(&*self.0, f)
    }
}

impl AnonymousInterface39 for AnonymousInterface31AsAnonymousInterface39 {
    fn __go_clone_box_anonymous_interface39(&self) -> Box<dyn AnonymousInterface39 + Send + Sync> {
        Box::new((*self).clone()) as Box<dyn AnonymousInterface39 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (*self.0).__go_as_any()
    }
    fn __go_adapted(&self) -> Option<&dyn Any> {
        Some(&self.0)
    }
    fn __go_eq_anonymous_interface39(&self, other: &(dyn AnonymousInterface39 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_adapted().and_then(|__adapted| __adapted.downcast_ref::<Box<dyn AnonymousInterface31 + Send + Sync>>()) {
            return (*self.0).__go_eq_anonymous_interface31(__other.as_ref());
        }
        if AnonymousInterface39::__go_as_any(self).type_id() != other.__go_as_any().type_id() {
            return false;
        }
        thread_local! { static COMPARING: std::cell::RefCell<Vec<(usize, usize)>> = std::cell::RefCell::new(Vec::new()); }
        let __pair = (self as *const Self as *const () as usize, std::ptr::addr_of!(*other) as *const () as usize);
        if COMPARING.with(|__comparing| { let __comparing = __comparing.borrow(); __comparing.contains(&__pair) || __comparing.contains(&(__pair.1, __pair.0)) }) {
            panic!("interface equality between values adapted to AnonymousInterface39 from two other interfaces");
        }
        COMPARING.with(|__comparing| __comparing.borrow_mut().push(__pair));
        let __eq = other.__go_eq_anonymous_interface39(self);
        COMPARING.with(|__comparing| { __comparing.borrow_mut().pop(); });
        __eq
    }
    fn value(&self) -> i64 {
        (*self.0).value()
    }
}

pub trait AnonymousInterface32: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface32(&self) -> Box<dyn AnonymousInterface32 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface32(&self, other: &(dyn AnonymousInterface32 + Send + Sync)) -> bool;
    fn key(&self) -> i64;
    fn value(&self) -> Arc<GoCell<Option<String>>>;
}

impl Clone for Box<dyn AnonymousInterface32 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface32::__go_clone_box_anonymous_interface32(self.as_ref())
    }
}

#[derive(Clone)]
pub struct AnonymousInterface32AsAnonymousInterface38(pub Box<dyn AnonymousInterface32 + Send + Sync>);

impl std::fmt::Display for AnonymousInterface32AsAnonymousInterface38 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        std::fmt::Display::fmt(&*self.0, f)
    }
}

impl AnonymousInterface38 for AnonymousInterface32AsAnonymousInterface38 {
    fn __go_clone_box_anonymous_interface38(&self) -> Box<dyn AnonymousInterface38 + Send + Sync> {
        Box::new((*self).clone()) as Box<dyn AnonymousInterface38 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (*self.0).__go_as_any()
    }
    fn __go_adapted(&self) -> Option<&dyn Any> {
        Some(&self.0)
    }
    fn __go_eq_anonymous_interface38(&self, other: &(dyn AnonymousInterface38 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_adapted().and_then(|__adapted| __adapted.downcast_ref::<Box<dyn AnonymousInterface32 + Send + Sync>>()) {
            return (*self.0).__go_eq_anonymous_interface32(__other.as_ref());
        }
        if AnonymousInterface38::__go_as_any(self).type_id() != other.__go_as_any().type_id() {
            return false;
        }
        thread_local! { static COMPARING: std::cell::RefCell<Vec<(usize, usize)>> = std::cell::RefCell::new(Vec::new()); }
        let __pair = (self as *const Self as *const () as usize, std::ptr::addr_of!(*other) as *const () as usize);
        if COMPARING.with(|__comparing| { let __comparing = __comparing.borrow(); __comparing.contains(&__pair) || __comparing.contains(&(__pair.1, __pair.0)) }) {
            panic!("interface equality between values adapted to AnonymousInterface38 from two other interfaces");
        }
        COMPARING.with(|__comparing| __comparing.borrow_mut().push(__pair));
        let __eq = other.__go_eq_anonymous_interface38(self);
        COMPARING.with(|__comparing| { __comparing.borrow_mut().pop(); });
        __eq
    }
    fn value(&self) -> Arc<GoCell<Option<String>>> {
        (*self.0).value()
    }
}

pub trait AnonymousInterface33: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface33(&self) -> Box<dyn AnonymousInterface33 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface33(&self, other: &(dyn AnonymousInterface33 + Send + Sync)) -> bool;
    fn key(&self) -> Arc<GoCell<Option<String>>>;
    fn value(&self) -> Arc<GoCell<Option<String>>>;
}

impl Clone for Box<dyn AnonymousInterface33 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface33::__go_clone_box_anonymous_interface33(self.as_ref())
    }
}

#[derive(Clone)]
pub struct AnonymousInterface33AsAnonymousInterface38(pub Box<dyn AnonymousInterface33 + Send + Sync>);

impl std::fmt::Display for AnonymousInterface33AsAnonymousInterface38 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        std::fmt::Display::fmt(&*self.0, f)
    }
}

impl AnonymousInterface38 for AnonymousInterface33AsAnonymousInterface38 {
    fn __go_clone_box_anonymous_interface38(&self) -> Box<dyn AnonymousInterface38 + Send + Sync> {
        Box::new((*self).clone()) as Box<dyn AnonymousInterface38 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (*self.0).__go_as_any()
    }
    fn __go_adapted(&self) -> Option<&dyn Any> {
        Some(&self.0)
    }
    fn __go_eq_anonymous_interface38(&self, other: &(dyn AnonymousInterface38 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_adapted().and_then(|__adapted| __adapted.downcast_ref::<Box<dyn AnonymousInterface33 + Send + Sync>>()) {
            return (*self.0).__go_eq_anonymous_interface33(__other.as_ref());
        }
        if AnonymousInterface38::__go_as_any(self).type_id() != other.__go_as_any().type_id() {
            return false;
        }
        thread_local! { static COMPARING: std::cell::RefCell<Vec<(usize, usize)>> = std::cell::RefCell::new(Vec::new()); }
        let __pair = (self as *const Self as *const () as usize, std::ptr::addr_of!(*other) as *const () as usize);
        if COMPARING.with(|__comparing| { let __comparing = __comparing.borrow(); __comparing.contains(&__pair) || __comparing.contains(&(__pair.1, __pair.0)) }) {
            panic!("interface equality between values adapted to AnonymousInterface38 from two other interfaces");
        }
        COMPARING.with(|__comparing| __comparing.borrow_mut().push(__pair));
        let __eq = other.__go_eq_anonymous_interface38(self);
        COMPARING.with(|__comparing| { __comparing.borrow_mut().pop(); });
        __eq
    }
    fn value(&self) -> Arc<GoCell<Option<String>>> {
        (*self.0).value()
    }
}

pub trait AnonymousInterface34: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface34(&self) -> Box<dyn AnonymousInterface34 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface34(&self, other: &(dyn AnonymousInterface34 + Send + Sync)) -> bool;
    fn both(&self) -> (Arc<GoCell<Option<String>>>, i64);
}

impl Clone for Box<dyn AnonymousInterface34 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface34::__go_clone_box_anonymous_interface34(self.as_ref())
    }
}

pub trait AnonymousInterface35: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface35(&self) -> Box<dyn AnonymousInterface35 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface35(&self, other: &(dyn AnonymousInterface35 + Send + Sync)) -> bool;
    fn both(&self) -> (i64, Arc<GoCell<Option<String>>>);
}

impl Clone for Box<dyn AnonymousInterface35 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface35::__go_clone_box_anonymous_interface35(self.as_ref())
    }
}

pub trait AnonymousInterface36: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface36(&self) -> Box<dyn AnonymousInterface36 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface36(&self, other: &(dyn AnonymousInterface36 + Send + Sync)) -> bool;
    fn swap(&self) -> Arc<GoCell<Option<pair<String, String>>>>;
}

impl Clone for Box<dyn AnonymousInterface36 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface36::__go_clone_box_anonymous_interface36(self.as_ref())
    }
}

pub trait AnonymousInterface37: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface37(&self) -> Box<dyn AnonymousInterface37 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface37(&self, other: &(dyn AnonymousInterface37 + Send + Sync)) -> bool;
    fn swap(&self) -> Arc<GoCell<Option<pair<String, i64>>>>;
}

impl Clone for Box<dyn AnonymousInterface37 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface37::__go_clone_box_anonymous_interface37(self.as_ref())
    }
}

pub trait AnonymousInterface38: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface38(&self) -> Box<dyn AnonymousInterface38 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_adapted(&self) -> Option<&dyn Any> { None }
    fn __go_eq_anonymous_interface38(&self, other: &(dyn AnonymousInterface38 + Send + Sync)) -> bool;
    fn value(&self) -> Arc<GoCell<Option<String>>>;
}

impl Clone for Box<dyn AnonymousInterface38 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface38::__go_clone_box_anonymous_interface38(self.as_ref())
    }
}

pub trait AnonymousInterface39: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface39(&self) -> Box<dyn AnonymousInterface39 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_adapted(&self) -> Option<&dyn Any> { None }
    fn __go_eq_anonymous_interface39(&self, other: &(dyn AnonymousInterface39 + Send + Sync)) -> bool;
    fn value(&self) -> i64;
}

impl Clone for Box<dyn AnonymousInterface39 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface39::__go_clone_box_anonymous_interface39(self.as_ref())
    }
}

pub trait AnonymousInterface40: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface40(&self) -> Box<dyn AnonymousInterface40 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface40(&self, other: &(dyn AnonymousInterface40 + Send + Sync)) -> bool;
    fn compare_and_swap(&self, __arg0: Arc<GoCell<Option<i64>>>, __arg1: Arc<GoCell<Option<i64>>>) -> bool;
}

impl Clone for Box<dyn AnonymousInterface40 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface40::__go_clone_box_anonymous_interface40(self.as_ref())
    }
}

pub trait AnonymousInterface41: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface41(&self) -> Box<dyn AnonymousInterface41 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface41(&self, other: &(dyn AnonymousInterface41 + Send + Sync)) -> bool;
    fn compare_and_swap(&self, __arg0: Arc<GoCell<Option<mine>>>, __arg1: Arc<GoCell<Option<mine>>>) -> bool;
}

impl Clone for Box<dyn AnonymousInterface41 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface41::__go_clone_box_anonymous_interface41(self.as_ref())
    }
}

#[derive(Debug, Clone)]
pub struct AnonymousStruct4 {
    pub a: Arc<GoCell<Option<i64>>>,
}
impl AnonymousStruct4 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.a.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            a: __go_clone_0_0,
        }
    }
}


impl Default for AnonymousStruct4 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            a: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for AnonymousStruct4 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.a.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Debug, Clone)]
pub struct AnonymousStruct5 {
    pub b: Arc<GoCell<Option<i64>>>,
}
impl AnonymousStruct5 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.b.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            b: __go_clone_0_0,
        }
    }
}


impl Default for AnonymousStruct5 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            b: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for AnonymousStruct5 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.b.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


impl<T: Any + GoValueClone + Send + Sync + 'static> r#box<T> {
    pub fn load(&self) -> Arc<GoCell<Option<T>>> {
        self.v.clone()
    }

    pub fn store(&mut self, v: T) {
        { let new_val = (*v.lock().unwrap().as_ref().unwrap()).go_value_clone(); *self.v.lock().unwrap() = Some(new_val); };
    }
}

impl<T: Any + Send + Sync + 'static> r#box<T> {
    pub fn all(&self) -> Arc<GoCell<Option<Vec<Arc<GoCell<Option<T>>>>>>> {
        Arc::new(GoCell::new(Some(vec![self.v.clone()])))
    }
}

impl<T: Any + GoValueClone + Send + Sync + 'static> r#box<T> {
    pub fn map(&self, f: Arc<GoCell<Option<Arc<dyn Fn(T) -> T + Send + Sync>>>>) -> Arc<GoCell<Option<T>>> {
        {
            let __f: Arc<dyn Fn(T) -> T + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                self.v.clone()
            )
        }
    }
}

impl<T: Any + GoValueClone + GoTypeParamFieldClone + Send + Sync + 'static> r#box<T> {
    pub fn keep(&self, p: Arc<GoCell<Option<T>>>, m: Arc<GoCell<Option<BTreeMap<String, T>>>>, c: GoChannel<T>, a: Arc<GoCell<Option<[T; 3]>>>) -> (Arc<GoCell<Option<T>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        ({ let __return_value_0 = self.v.clone(); __return_value_0 }, Arc::new(GoCell::new(None)))
    }
}

impl<T: Any + Send + Sync + 'static> r#box<T> {
    pub fn many(&self, vs: Arc<GoCell<Option<Vec<T>>>>) -> i64 {
        let mut vs = Arc::new(GoCell::new((*vs.lock().unwrap()).clone()));
        return ({ let __len = (*vs.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64;
    }

    pub fn self_(&self) -> Arc<GoCell<Option<r#box<T>>>> {
        if let Some(mut b) = go_take_receiver_handle::<Self>(self as *const Self as usize) {
        return b.clone();
        } else {
        Arc::new(GoCell::new(Some(self.clone())))
        }
    }

    pub fn nest(&self) -> Arc<GoCell<Option<pair<String, Vec<Arc<GoCell<Option<T>>>>>>>> {
        Arc::new(GoCell::new(Some(pair::<String, Vec<Arc<GoCell<Option<T>>>>> { ..Default::default() })))
    }
}

impl<T: Any + GoValueClone + Send + Sync + 'static> r#box<T> {
    pub fn any(&self, i: Arc<GoCell<Option<Unknown>>>) -> Arc<GoCell<Option<T>>> {
        (*i.lock().unwrap().as_ref().unwrap()).load()
    }
}

impl<T: Any + GoValueClone + GoTypeParamFieldClone + Send + Sync + 'static> r#box<T> {
    pub fn str(&self, s: Arc<GoCell<Option<AnonymousStruct6>>>) -> Arc<GoCell<Option<T>>> {
        (*s.lock().unwrap().as_ref().unwrap()).a.clone()
    }
}

impl<K: Any + GoComparable + GoValueClone + GoTypeParamFieldClone + Send + Sync + 'static, V: Any + GoValueClone + GoTypeParamFieldClone + Send + Sync + 'static> pair<K, V> {
    pub fn key(&self) -> Arc<GoCell<Option<K>>> {
        self.k.clone()
    }

    pub fn value(&self) -> Arc<GoCell<Option<V>>> {
        self.v.clone()
    }

    pub fn both(&self) -> (Arc<GoCell<Option<K>>>, Arc<GoCell<Option<V>>>) {
        ({ let __return_value_0 = self.k.clone(); __return_value_0 }, { let __return_value_1 = self.v.clone(); __return_value_1 })
    }
}

impl<K: Any + GoComparable + GoTypeParamFieldClone + Send + Sync + 'static, V: Any + GoTypeParamFieldClone + Send + Sync + 'static> pair<K, V> {
    pub fn swap(&self) -> Arc<GoCell<Option<pair<String, K>>>> {
        Arc::new(GoCell::new(Some(pair::<String, K> { k: Arc::new(GoCell::new(Some("s".to_string()))), v: { let __field = self.k.clone(); __field }, ..Default::default() })))
    }
}

impl<K: Any + GoComparable + GoValueClone + GoTypeParamFieldClone + Send + Sync + 'static, V: Any + GoValueClone + GoTypeParamFieldClone + Send + Sync + 'static> pair<K, V> {
    pub fn string(&self) -> Arc<GoCell<Option<V>>> {
        self.v.clone()
    }
}

impl<T: Any + GoValueClone + GoTypeParamFieldClone + Send + Sync + 'static> failing<T> {
    pub fn error(&self) -> Arc<GoCell<Option<T>>> {
        self.v.clone()
    }
}

impl holds {
    pub fn all(&self) -> Arc<GoCell<Option<Vec<Arc<GoCell<Option<T>>>>>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.all()
    }

    pub fn any(&self, i: Arc<GoCell<Option<Unknown>>>) -> Arc<GoCell<Option<T>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.any(i)
    }

    pub fn keep(&self, p: Arc<GoCell<Option<T>>>, m: Arc<GoCell<Option<BTreeMap<String, T>>>>, c: GoChannel<T>, a: Arc<GoCell<Option<[T; 3]>>>) -> (Arc<GoCell<Option<T>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.keep(p, m, c, a)
    }

    pub fn load(&self) -> Arc<GoCell<Option<T>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.load()
    }

    pub fn many(&self, vs: Arc<GoCell<Option<Vec<T>>>>) -> i64 {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.many(vs)
    }

    pub fn map(&self, f: Arc<GoCell<Option<Arc<dyn Fn(T) -> T + Send + Sync>>>>) -> Arc<GoCell<Option<T>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.map(f)
    }

    pub fn nest(&self) -> Arc<GoCell<Option<pair<String, Vec<Arc<GoCell<Option<T>>>>>>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.nest()
    }

    pub fn self_(&self) -> Arc<GoCell<Option<r#box<T>>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let __recv_ptr = go_hint_receiver(&embedded);
        let embedded_ref = unsafe { &*__recv_ptr };
        embedded_ref.self_()
    }

    pub fn store(&mut self, v: T) {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.store(v)
    }

    pub fn str(&self, s: Arc<GoCell<Option<AnonymousStruct6>>>) -> Arc<GoCell<Option<T>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.str(s)
    }
}

impl AnonymousInterface17 for holds {
    fn many(&self, __arg0: Arc<GoCell<Option<Vec<String>>>>) -> i64 {
        holds::many(self, __arg0)
    }
    fn __go_clone_box_anonymous_interface17(&self) -> Box<dyn AnonymousInterface17 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface17 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_anonymous_interface17(&self, other: &(dyn AnonymousInterface17 + Send + Sync)) -> bool {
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

impl AnonymousInterface17 for holdsPtr {
    fn many(&self, __arg0: Arc<GoCell<Option<Vec<String>>>>) -> i64 {
        let __recv_ptr: *const holds = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const holds };
        let __recv = unsafe { &*__recv_ptr };
        holds::many(__recv, __arg0)
    }
    fn __go_clone_box_anonymous_interface17(&self) -> Box<dyn AnonymousInterface17 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface17 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_anonymous_interface17(&self, other: &(dyn AnonymousInterface17 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<holdsPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl AnonymousInterface19 for holds {
    fn self_(&self) -> Arc<GoCell<Option<r#box<String>>>> {
        holds::self_(self)
    }
    fn __go_clone_box_anonymous_interface19(&self) -> Box<dyn AnonymousInterface19 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface19 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_anonymous_interface19(&self, other: &(dyn AnonymousInterface19 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<holds>() {
            false
        } else {
            false
        }
    }
}

impl AnonymousInterface19 for holdsPtr {
    fn self_(&self) -> Arc<GoCell<Option<r#box<String>>>> {
        let __recv_ptr: *const holds = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const holds };
        let __recv = unsafe { &*__recv_ptr };
        holds::self_(__recv)
    }
    fn __go_clone_box_anonymous_interface19(&self) -> Box<dyn AnonymousInterface19 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface19 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_anonymous_interface19(&self, other: &(dyn AnonymousInterface19 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<holdsPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl AnonymousInterface22 for holds {
    fn nest(&self) -> Arc<GoCell<Option<pair<String, Vec<String>>>>> {
        holds::nest(self)
    }
    fn __go_clone_box_anonymous_interface22(&self) -> Box<dyn AnonymousInterface22 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface22 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_anonymous_interface22(&self, other: &(dyn AnonymousInterface22 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<holds>() {
            false
        } else {
            false
        }
    }
}

impl AnonymousInterface22 for holdsPtr {
    fn nest(&self) -> Arc<GoCell<Option<pair<String, Vec<String>>>>> {
        let __recv_ptr: *const holds = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const holds };
        let __recv = unsafe { &*__recv_ptr };
        holds::nest(__recv)
    }
    fn __go_clone_box_anonymous_interface22(&self) -> Box<dyn AnonymousInterface22 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface22 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_anonymous_interface22(&self, other: &(dyn AnonymousInterface22 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<holdsPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl AnonymousInterface3 for holds {
    fn all(&self) -> Arc<GoCell<Option<Vec<String>>>> {
        holds::all(self)
    }
    fn __go_clone_box_anonymous_interface3(&self) -> Box<dyn AnonymousInterface3 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface3 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_anonymous_interface3(&self, other: &(dyn AnonymousInterface3 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<holds>() {
            false
        } else {
            false
        }
    }
}

impl AnonymousInterface3 for holdsPtr {
    fn all(&self) -> Arc<GoCell<Option<Vec<String>>>> {
        let __recv_ptr: *const holds = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const holds };
        let __recv = unsafe { &*__recv_ptr };
        holds::all(__recv)
    }
    fn __go_clone_box_anonymous_interface3(&self) -> Box<dyn AnonymousInterface3 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface3 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_anonymous_interface3(&self, other: &(dyn AnonymousInterface3 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<holdsPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl AnonymousInterface6 for holds {
    fn store(&mut self, __arg0: Arc<GoCell<Option<String>>>) {
        holds::store(self, __arg0)
    }
    fn __go_clone_box_anonymous_interface6(&self) -> Box<dyn AnonymousInterface6 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface6 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_anonymous_interface6(&self, other: &(dyn AnonymousInterface6 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<holds>() {
            false
        } else {
            false
        }
    }
}

impl AnonymousInterface6 for holdsPtr {
    fn store(&mut self, __arg0: Arc<GoCell<Option<String>>>) {
        let __recv_ptr: *mut holds = { let mut __recv_guard = self.0.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut holds };
        let __recv = unsafe { &mut *__recv_ptr };
        holds::store(__recv, __arg0)
    }
    fn __go_clone_box_anonymous_interface6(&self) -> Box<dyn AnonymousInterface6 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface6 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_anonymous_interface6(&self, other: &(dyn AnonymousInterface6 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<holdsPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl loadString for holds {
    fn load(&self) -> Arc<GoCell<Option<String>>> {
        holds::load(self)
    }
    fn __go_clone_box_load_string(&self) -> Box<dyn loadString + Send + Sync> {
        Box::new(self.clone()) as Box<dyn loadString + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_load_string(&self, other: &(dyn loadString + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<holds>() {
            false
        } else {
            false
        }
    }
}

impl loadString for holdsPtr {
    fn load(&self) -> Arc<GoCell<Option<String>>> {
        let __recv_ptr: *const holds = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const holds };
        let __recv = unsafe { &*__recv_ptr };
        holds::load(__recv)
    }
    fn __go_clone_box_load_string(&self) -> Box<dyn loadString + Send + Sync> {
        Box::new(self.clone()) as Box<dyn loadString + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_load_string(&self, other: &(dyn loadString + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<holdsPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl<T: Any + Send + Sync + 'static> holdsOf<T> {
    pub fn all(&self) -> Arc<GoCell<Option<Vec<Arc<GoCell<Option<T>>>>>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.all()
    }

    pub fn any(&self, i: Arc<GoCell<Option<Unknown>>>) -> Arc<GoCell<Option<T>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.any(i)
    }

    pub fn keep(&self, p: Arc<GoCell<Option<T>>>, m: Arc<GoCell<Option<BTreeMap<String, T>>>>, c: GoChannel<T>, a: Arc<GoCell<Option<[T; 3]>>>) -> (Arc<GoCell<Option<T>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.keep(p, m, c, a)
    }

    pub fn load(&self) -> Arc<GoCell<Option<T>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.load()
    }

    pub fn many(&self, vs: Arc<GoCell<Option<Vec<T>>>>) -> i64 {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.many(vs)
    }

    pub fn map(&self, f: Arc<GoCell<Option<Arc<dyn Fn(T) -> T + Send + Sync>>>>) -> Arc<GoCell<Option<T>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.map(f)
    }

    pub fn nest(&self) -> Arc<GoCell<Option<pair<String, Vec<Arc<GoCell<Option<T>>>>>>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.nest()
    }

    pub fn self_(&self) -> Arc<GoCell<Option<r#box<T>>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let __recv_ptr = go_hint_receiver(&embedded);
        let embedded_ref = unsafe { &*__recv_ptr };
        embedded_ref.self_()
    }

    pub fn store(&mut self, v: T) {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.store(v)
    }

    pub fn str(&self, s: Arc<GoCell<Option<AnonymousStruct6>>>) -> Arc<GoCell<Option<T>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.str(s)
    }
}

pub fn is<I: Any + Send + Sync + 'static>(v: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> bool {
    let (_, mut ok) = ({
        let val = v.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<I>() {
                (Arc::new(GoCell::new(Some(typed_val.clone()))), true)
            } else {
                (Arc::new(GoCell::new(None::<I>)), false)
            }
        } else {
            (Arc::new(GoCell::new(None::<I>)), false)
        }
    });
    ok
}

pub fn sw(v: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> Arc<GoCell<Option<String>>> {
    {
    let _ts_subject = v.clone();
    let _ts_guard = _ts_subject.lock().unwrap();
    let _ts_is_nil = _ts_guard.as_ref().map_or(true, |__v| (**__v).is::<GoNilAny>());
    let _ts_val: Option<&(dyn Any + Send + Sync)> = _ts_guard.as_ref().map(|__v| {
        let mut __any = __v.as_ref() as &(dyn Any + Send + Sync);
        while let Some(__boxed) = __any.downcast_ref::<Box<dyn Any + Send + Sync>>() {
            __any = __boxed.as_ref() as &(dyn Any + Send + Sync);
        }
        __any
    });
    if false {
        let x: Arc<GoCell<Option<Box<dyn loadInt + Send + Sync>>>> = Arc::new(GoCell::new(None::<Box<dyn loadInt + Send + Sync>>));
        std::mem::drop(_ts_guard);
        return Arc::new(GoCell::new(Some(format!("{}{}", format!("{}", "int ".to_string()), format!("{}", { let __recv = (*x.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.load(); __result })))));;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<holdsPtr>()).is_some() || _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<holds>>>>()).is_some() {
        let x: Arc<GoCell<Option<Box<dyn loadString + Send + Sync>>>> = if let Some(typed_val) = _ts_val.and_then(|__v| __v.downcast_ref::<holdsPtr>()) {
            Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn loadString + Send + Sync>)))
        } else if let Some(typed_val) = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<holds>>>>()) {
            Arc::new(GoCell::new(Some(Box::new(holdsPtr(typed_val.clone())) as Box<dyn loadString + Send + Sync>)))
        } else {
            panic!("type switch interface case condition matched no concrete implementor")
        };
        std::mem::drop(_ts_guard);
        return Arc::new(GoCell::new(Some(format!("{}{}", format!("{}", "string ".to_string()), format!("{}", (*{ let __recv = (*x.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.load(); __result }.lock().unwrap().as_ref().unwrap()))))));;
    } else if false {
        let x: Arc<GoCell<Option<Box<dyn loader + Send + Sync>>>> = Arc::new(GoCell::new(None::<Box<dyn loader + Send + Sync>>));
        std::mem::drop(_ts_guard);
        return Arc::new(GoCell::new(Some(format!("{}{}", format!("{}", "mine ".to_string()), format!("{}", (*{ let __recv = (*x.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.load(); __result }.lock().unwrap().as_ref().unwrap()))))));;
    } else if false {
        let x: Arc<GoCell<Option<Box<dyn ptrLoader + Send + Sync>>>> = Arc::new(GoCell::new(None::<Box<dyn ptrLoader + Send + Sync>>));
        std::mem::drop(_ts_guard);
        return Arc::new(GoCell::new(Some(format!("{}{}", format!("{}", "*int ".to_string()), format!("{}", { let __nil_result = (*{ let __recv = (*x.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.load(); __result }.lock().unwrap()).is_some(); __nil_result })))));;
    } else if false {
        let x: Arc<GoCell<Option<Box<dyn ptrLoader + Send + Sync>>>> = Arc::new(GoCell::new(None::<Box<dyn ptrLoader + Send + Sync>>));
        std::mem::drop(_ts_guard);
        return Arc::new(GoCell::new(Some(format!("{}{}", format!("{}", "*mine ".to_string()), format!("{}", { let __nil_result = (*{ let __recv = (*x.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.load(); __result }.lock().unwrap()).is_some(); __nil_result })))));;
    } else if false {
        let x: Arc<GoCell<Option<Box<dyn AnonymousInterface1 + Send + Sync>>>> = Arc::new(GoCell::new(None::<Box<dyn AnonymousInterface1 + Send + Sync>>));
        std::mem::drop(_ts_guard);
        return Arc::new(GoCell::new(Some(format!("{}{}", format!("{}", "[]int ".to_string()), format!("{}", format_slice(&{ let __recv = (*x.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.load(); __result }))))));;
    } else if _ts_is_nil {
        let x = _ts_subject.clone();
        std::mem::drop(_ts_guard);
        return Arc::new(GoCell::new(Some("nil".to_string())));;
    }
    }
    Arc::new(GoCell::new(Some("none".to_string())))
}

pub fn sw_of<T: Any + Send + Sync + 'static>(v: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> Arc<GoCell<Option<String>>> {
    {
    let _ts_subject = v.clone();
    let _ts_guard = _ts_subject.lock().unwrap();
    let _ts_is_nil = _ts_guard.as_ref().map_or(true, |__v| (**__v).is::<GoNilAny>());
    let _ts_val: Option<&(dyn Any + Send + Sync)> = _ts_guard.as_ref().map(|__v| {
        let mut __any = __v.as_ref() as &(dyn Any + Send + Sync);
        while let Some(__boxed) = __any.downcast_ref::<Box<dyn Any + Send + Sync>>() {
            __any = __boxed.as_ref() as &(dyn Any + Send + Sync);
        }
        __any
    });
    if false {
        std::mem::drop(_ts_guard);
        return Arc::new(GoCell::new(Some("slice".to_string())));;
    } else if false {
        std::mem::drop(_ts_guard);
        return Arc::new(GoCell::new(Some("itself".to_string())));;
    } else if false {
        std::mem::drop(_ts_guard);
        return Arc::new(GoCell::new(Some("mapper".to_string())));;
    }
    }
    Arc::new(GoCell::new(Some("none".to_string())))
}

pub fn local_a() -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> {
    type T = AnonymousStruct1;
    Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(r#box::<T> { ..Default::default() }))).clone()) as Box<dyn Any + Send + Sync>)))
}

pub fn local_b(v: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> bool {
    type T = AnonymousStruct1;
    let (_, mut ok) = ({
        let val = v.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            (Arc::new(GoCell::new(None::<Box<dyn GoAnonymousInterface1 + Send + Sync>>)), false)
        } else {
            (Arc::new(GoCell::new(None::<Box<dyn GoAnonymousInterface1 + Send + Sync>>)), false)
        }
    });
    ok
}

pub fn r#try(name: Arc<GoCell<Option<String>>>, f: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let name_defer_captured = name.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {}", format!("{}", { let __v = (*name_defer_captured.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __text = match (go_recover()).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };

        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
    }));
    match __go_panic_result {
        Ok(__go_value) => {
            go_restore_panic_hook(__go_previous_panic_hook);
            __go_value
        }
        Err(__go_panic_payload) => {
            let __go_outer_panic = go_take_panic_payload();
            go_store_panic_payload(__go_panic_payload);
            while let Some(f) = __defer_stack.pop() {
                if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                    go_store_panic_payload(__go_defer_panic);
                }
            }
            go_restore_panic_hook(__go_previous_panic_hook);
            go_resume_unrecovered_panic(__go_outer_panic);
            ()
        }
    }
}

fn main() {
    go_install_panic_exit();
    ::example_a_p::__go_init_all();
    ::example_b_p::__go_init_all();
    ::example_gen::__go_init_all();

    let mut vals = Arc::new(GoCell::new(Some(vec![
        Box::new(Arc::new(GoCell::new(Some(r#box::<i64> { v: Arc::new(GoCell::new(Some(1))), ..Default::default() }))).clone()) as Box<dyn Any + Send + Sync>,
        Box::new(Arc::new(GoCell::new(Some(r#box::<String> { v: Arc::new(GoCell::new(Some("s".to_string()))), ..Default::default() }))).clone()) as Box<dyn Any + Send + Sync>,
        Box::new(Arc::new(GoCell::new(Some(r#box::<mine> { v: Arc::new(GoCell::new(Some(mine { v: Arc::new(GoCell::new(Some(2))), ..Default::default() }))), ..Default::default() }))).clone()) as Box<dyn Any + Send + Sync>,
        Box::new(Arc::new(GoCell::new(Some(r#box::<Arc<GoCell<Option<i64>>>> { ..Default::default() }))).clone()) as Box<dyn Any + Send + Sync>,
        Box::new(Arc::new(GoCell::new(Some(r#box::<Arc<GoCell<Option<mine>>>> { ..Default::default() }))).clone()) as Box<dyn Any + Send + Sync>,
        Box::new(Arc::new(GoCell::new(Some(r#box::<Vec<i64>> { v: Arc::new(GoCell::new(Some(vec![3i64]))), ..Default::default() }))).clone()) as Box<dyn Any + Send + Sync>,
        { go_register_any_runtime_type::<Arc<GoCell<Option<holds>>>>("*main.holds", |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<holds>>>>().expect("registered interface formatter type mismatch"); go_format_any_pointer(false, Arc::as_ptr(__typed) as *const (), || __typed.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false), || match { let __pointee = (*__typed.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{}", __pointee), None => "<nil>".to_string() }) }, |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<holds>>>>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Arc<GoCell<Option<holds>>>>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Arc<GoCell<Option<holds>>>>().map_or(false, |__r| Arc::ptr_eq(__l, __r) || (__l.try_lock().map_or(false, |__guard| __guard.is_none()) && __r.try_lock().map_or(false, |__guard| __guard.is_none()))) })); Box::new({
            let __owner = Arc::new(GoCell::new(Some(holds { r#box: Arc::new(GoCell::new(Some(r#box::<String> { v: Arc::new(GoCell::new(Some("h".to_string()))), ..Default::default() }))), ..Default::default() })));
            let __embedded = { let __owner_guard = __owner.lock().unwrap(); __owner_guard.as_ref().unwrap().r#box.clone() };
            let __embedded_key = { let __embedded_guard = __embedded.lock().unwrap(); __embedded_guard.as_ref().map(|__v| __v as *const _ as usize).unwrap_or(0) };
            go_register_embedded_owner(__embedded_key, __owner.clone());
            __owner
        }.clone()) as Box<dyn Any + Send + Sync> },
        Box::new(holdsOf::<i64> {
            r#box: Arc::new(GoCell::new(Some(r#box::<i64> { v: Arc::new(GoCell::new(Some(4))), ..Default::default() }))).clone(),
            n: Arc::new(GoCell::new(Some(0))),
            ..Default::default()
        }) as Box<dyn Any + Send + Sync>,
        Box::new({
            let __owner = Arc::new(GoCell::new(Some(holdsOf::<String> {
                r#box: Arc::new(GoCell::new(Some(r#box::<String> { v: Arc::new(GoCell::new(Some("x".to_string()))), ..Default::default() }))).clone(),
                n: Arc::new(GoCell::new(Some(1))),
                ..Default::default()
            })));
            let __embedded = { let __owner_guard = __owner.lock().unwrap(); __owner_guard.as_ref().unwrap().r#box.clone() };
            let __embedded_key = { let __embedded_guard = __embedded.lock().unwrap(); __embedded_guard.as_ref().map(|__v| __v as *const _ as usize).unwrap_or(0) };
            go_register_embedded_owner(__embedded_key, __owner.clone());
            __owner
        }.clone()) as Box<dyn Any + Send + Sync>,
        Box::new(Arc::new(GoCell::new(Some(GoAtomicPointer::<mine>::default()))).clone()) as Box<dyn Any + Send + Sync>,
        Box::new(Arc::new(GoCell::new(Some(GoAtomicPointer::<i64>::default()))).clone()) as Box<dyn Any + Send + Sync>,
        Box::new(Arc::new(GoCell::new(Some(atomic_Int64::default()))).clone()) as Box<dyn Any + Send + Sync>,
        Box::new(GoNilAny) as Box<dyn Any + Send + Sync>,
        Box::new(5i64) as Box<dyn Any + Send + Sync>,
        Box::new(r#box::<i64> { ..Default::default() }) as Box<dyn Any + Send + Sync>,
    ])));
    { let __range_holder = vals.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_len = __range_guard.as_ref().map(|__v| __v.len()).unwrap_or(0); std::mem::drop(__range_guard); let __range_values = 0..__range_len; for (__range_index, v) in __range_values.map(|__range_index| { let __range_guard = __range_holder.lock().unwrap(); go_any_clone(__range_guard.as_ref().unwrap()[__range_index].as_ref()) }).enumerate() {
        let i = __range_index as i64;
        println!("{} {} {} {} {} {} {} {} {} {} {}", format!("{}", i), format!("{}", (*sw(Arc::new(GoCell::new(Some(go_any_clone(v.as_ref()))))).lock().unwrap().as_ref().unwrap())), format!("{}", (*sw_of::<i64>(Arc::new(GoCell::new(Some(go_any_clone(v.as_ref()))))).lock().unwrap().as_ref().unwrap())), format!("{}", (*sw_of::<String>(Arc::new(GoCell::new(Some(go_any_clone(v.as_ref()))))).lock().unwrap().as_ref().unwrap())), format!("{}", is::<Box<dyn loadInt + Send + Sync>>(Arc::new(GoCell::new(Some(go_any_clone(v.as_ref())))))), format!("{}", is::<Box<dyn loadString + Send + Sync>>(Arc::new(GoCell::new(Some(go_any_clone(v.as_ref())))))), format!("{}", is::<Box<dyn loader + Send + Sync>>(Arc::new(GoCell::new(Some(go_any_clone(v.as_ref())))))), format!("{}", is::<Box<dyn ptrLoader + Send + Sync>>(Arc::new(GoCell::new(Some(go_any_clone(v.as_ref())))))), format!("{}", is::<Box<dyn ptrLoader + Send + Sync>>(Arc::new(GoCell::new(Some(go_any_clone(v.as_ref())))))), format!("{}", is::<Box<dyn mapper + Send + Sync>>(Arc::new(GoCell::new(Some(go_any_clone(v.as_ref())))))), format!("{}", is::<Box<dyn mapper + Send + Sync>>(Arc::new(GoCell::new(Some(go_any_clone(v.as_ref())))))));
    } }
    let mut b = Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(r#box::<i64> { v: Arc::new(GoCell::new(Some(7))), ..Default::default() }))).clone()) as Box<dyn Any + Send + Sync>)));
    println!("{} {} {}", format!("{}", is::<Box<dyn AnonymousInterface2 + Send + Sync>>(go_any_handle_copy(&b))), format!("{}", is::<Box<dyn AnonymousInterface3 + Send + Sync>>(go_any_handle_copy(&b))), format!("{}", is::<Box<dyn AnonymousInterface4 + Send + Sync>>(go_any_handle_copy(&b))));
    println!("{} {} {}", format!("{}", is::<Box<dyn AnonymousInterface5 + Send + Sync>>(go_any_handle_copy(&b))), format!("{}", is::<Box<dyn AnonymousInterface6 + Send + Sync>>(go_any_handle_copy(&b))), format!("{}", is::<Box<dyn AnonymousInterface7 + Send + Sync>>(go_any_handle_copy(&b))));
    println!("{} {} {}", format!("{}", is::<Box<dyn AnonymousInterface8 + Send + Sync>>(go_any_handle_copy(&b))), format!("{}", is::<Box<dyn AnonymousInterface9 + Send + Sync>>(go_any_handle_copy(&b))), format!("{}", is::<Box<dyn AnonymousInterface10 + Send + Sync>>(go_any_handle_copy(&b))));
    println!("{} {} {} {}", format!("{}", is::<Box<dyn AnonymousInterface11 + Send + Sync>>(go_any_handle_copy(&b))), format!("{}", is::<Box<dyn AnonymousInterface12 + Send + Sync>>(go_any_handle_copy(&b))), format!("{}", is::<Box<dyn AnonymousInterface13 + Send + Sync>>(go_any_handle_copy(&b))), format!("{}", is::<Box<dyn AnonymousInterface14 + Send + Sync>>(go_any_handle_copy(&b))));
    println!("{} {} {}", format!("{}", is::<Box<dyn AnonymousInterface15 + Send + Sync>>(go_any_handle_copy(&b))), format!("{}", is::<Box<dyn AnonymousInterface16 + Send + Sync>>(go_any_handle_copy(&b))), format!("{}", is::<Box<dyn AnonymousInterface17 + Send + Sync>>(go_any_handle_copy(&b))));
    println!("{} {} {}", format!("{}", is::<Box<dyn AnonymousInterface18 + Send + Sync>>(go_any_handle_copy(&b))), format!("{}", is::<Box<dyn AnonymousInterface19 + Send + Sync>>(go_any_handle_copy(&b))), format!("{}", is::<Box<dyn AnonymousInterface20 + Send + Sync>>(go_any_handle_copy(&b))));
    println!("{} {} {}", format!("{}", is::<Box<dyn AnonymousInterface21 + Send + Sync>>(go_any_handle_copy(&b))), format!("{}", is::<Box<dyn AnonymousInterface22 + Send + Sync>>(go_any_handle_copy(&b))), format!("{}", is::<Box<dyn AnonymousInterface23 + Send + Sync>>(go_any_handle_copy(&b))));
    println!("{} {} {} {}", format!("{}", is::<Box<dyn AnonymousInterface24 + Send + Sync>>(go_any_handle_copy(&b))), format!("{}", is::<Box<dyn AnonymousInterface25 + Send + Sync>>(go_any_handle_copy(&b))), format!("{}", is::<Box<dyn AnonymousInterface26 + Send + Sync>>(go_any_handle_copy(&b))), format!("{}", is::<Box<dyn AnonymousInterface27 + Send + Sync>>(go_any_handle_copy(&b))));
    println!("{} {} {}", format!("{}", is::<Box<dyn AnonymousInterface28 + Send + Sync>>(go_any_handle_copy(&b))), format!("{}", is::<Box<dyn AnonymousInterface29 + Send + Sync>>(go_any_handle_copy(&b))), format!("{}", is::<Box<dyn AnonymousInterface30 + Send + Sync>>(go_any_handle_copy(&b))));
    let mut p = Arc::new(GoCell::new(Some(Box::new(pair::<String, i64> { k: Arc::new(GoCell::new(Some("k".to_string()))), v: Arc::new(GoCell::new(Some(9))), ..Default::default() }) as Box<dyn Any + Send + Sync>)));
    println!("{} {} {} {} {} {} {}", format!("{}", is::<Box<dyn AnonymousInterface31 + Send + Sync>>(go_any_handle_copy(&p))), format!("{}", is::<Box<dyn AnonymousInterface32 + Send + Sync>>(go_any_handle_copy(&p))), format!("{}", is::<Box<dyn AnonymousInterface33 + Send + Sync>>(go_any_handle_copy(&p))), format!("{}", is::<Box<dyn AnonymousInterface34 + Send + Sync>>(go_any_handle_copy(&p))), format!("{}", is::<Box<dyn AnonymousInterface35 + Send + Sync>>(go_any_handle_copy(&p))), format!("{}", is::<Box<dyn AnonymousInterface36 + Send + Sync>>(go_any_handle_copy(&p))), format!("{}", is::<Box<dyn AnonymousInterface37 + Send + Sync>>(go_any_handle_copy(&p))));
    println!("{} {} {} {}", format!("{}", is::<fmt_Stringer>(go_any_handle_copy(&p))), format!("{}", is::<fmt_Stringer>(Arc::new(GoCell::new(Some(Box::new(pair::<i64, String> { k: Arc::new(GoCell::new(Some(1))), v: Arc::new(GoCell::new(Some("text".to_string()))), ..Default::default() }) as Box<dyn Any + Send + Sync>))))), format!("{}", { let __text = match p.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }), format!("{}", pair::<i64, String> { k: Arc::new(GoCell::new(Some(1))), v: Arc::new(GoCell::new(Some("text".to_string()))), ..Default::default() }));
    println!("{} {} {} {}", format!("{}", is::<Arc<dyn StdError + Send + Sync>>(Arc::new(GoCell::new(Some(Box::new(failing::<i64> { v: Arc::new(GoCell::new(Some(3))), ..Default::default() }) as Box<dyn Any + Send + Sync>))))), format!("{}", is::<Arc<dyn StdError + Send + Sync>>(Arc::new(GoCell::new(Some(Box::new(failing::<String> { v: Arc::new(GoCell::new(Some("bad".to_string()))), ..Default::default() }) as Box<dyn Any + Send + Sync>))))), format!("{}", failing::<i64> { v: Arc::new(GoCell::new(Some(3))), ..Default::default() }), format!("{}", failing::<String> { v: Arc::new(GoCell::new(Some("bad".to_string()))), ..Default::default() }));
    println!("{}", format!("{}", local_b(local_a().clone())));
    println!("{} {} {} {} {} {}", format!("{}", is::<Box<dyn loader + Send + Sync>>(Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(r#box::<u8> { ..Default::default() }))).clone()) as Box<dyn Any + Send + Sync>))).clone())), format!("{}", is::<Box<dyn loader + Send + Sync>>(Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(r#box::<i32> { ..Default::default() }))).clone()) as Box<dyn Any + Send + Sync>))).clone())), format!("{}", is::<Box<dyn loader + Send + Sync>>(Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(r#box::<Box<dyn Any + Send + Sync>> { ..Default::default() }))).clone()) as Box<dyn Any + Send + Sync>))).clone())), format!("{}", is::<Box<dyn loader + Send + Sync>>(Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(r#box::<Arc<dyn StdError + Send + Sync>> { ..Default::default() }))).clone()) as Box<dyn Any + Send + Sync>))).clone())), format!("{}", is::<Box<dyn loader + Send + Sync>>(Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(r#box::<Arc<dyn StdError + Send + Sync>> { ..Default::default() }))).clone()) as Box<dyn Any + Send + Sync>))).clone())), format!("{}", is::<Box<dyn loader + Send + Sync>>(Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(r#box::<Arc<dyn StdError + Send + Sync>> { ..Default::default() }))).clone()) as Box<dyn Any + Send + Sync>))).clone())));
    let mut h = Arc::new(GoCell::new(Some(Box::new(unique::make("u".to_string())) as Box<dyn Any + Send + Sync>)));
    println!("{} {} {} {}", format!("{}", is::<Box<dyn AnonymousInterface38 + Send + Sync>>(go_any_handle_copy(&h))), format!("{}", is::<Box<dyn AnonymousInterface39 + Send + Sync>>(go_any_handle_copy(&h))), format!("{}", is::<Box<dyn AnonymousInterface40 + Send + Sync>>(Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(GoAtomicPointer::<mine>::default()))).clone()) as Box<dyn Any + Send + Sync>))).clone())), format!("{}", is::<Box<dyn AnonymousInterface41 + Send + Sync>>(Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(GoAtomicPointer::<mine>::default()))).clone()) as Box<dyn Any + Send + Sync>))).clone())));
    let b_closure_clone = b.clone(); r#try(
        Arc::new(GoCell::new(Some("load".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", (*{ let __recv = ({
        let val = b_closure_clone.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<holdsPtr>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn loadString + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<holds>>>>() {
                Arc::new(GoCell::new(Some(Box::new(holdsPtr(typed_val.clone())) as Box<dyn loadString + Send + Sync>)))
            } else {
                panic!("type assertion failed")
            }
        } else {
            panic!("type assertion on nil interface")
        }
    }); let mut __recv = (*__recv.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.load(); __result }.lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let b_closure_clone = b.clone(); r#try(
        Arc::new(GoCell::new(Some("load int".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", { let __recv = ({
        let val = b_closure_clone.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            panic!("type assertion failed")
        } else {
            panic!("type assertion on nil interface")
        }
    }); let mut __recv = (*__recv.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.load(); __result }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let b_closure_clone = b.clone(); r#try(
        Arc::new(GoCell::new(Some("generic".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", (*{ let __recv = ({
        let val = b_closure_clone.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<holdsPtr>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn loader + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<holds>>>>() {
                Arc::new(GoCell::new(Some(Box::new(holdsPtr(typed_val.clone())) as Box<dyn loader + Send + Sync>)))
            } else {
                panic!("type assertion failed")
            }
        } else {
            panic!("type assertion on nil interface")
        }
    }); let mut __recv = (*__recv.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.load(); __result }.lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("pointer".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", (*{
            let __recv = ({
        let val = Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(GoAtomicPointer::<mine>::default()))).clone()) as Box<dyn Any + Send + Sync>))).clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            panic!("type assertion failed")
        } else {
            panic!("type assertion on nil interface")
        }
    });
            let mut __recv = (*__recv.lock().unwrap().as_ref().unwrap()).clone();
            let __result = __recv.load();
            __result
        }.lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("value receiver".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", {
            let __recv = ({
        let val = Arc::new(GoCell::new(Some(Box::new(r#box::<i64> { ..Default::default() }) as Box<dyn Any + Send + Sync>))).clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            panic!("type assertion failed")
        } else {
            panic!("type assertion on nil interface")
        }
    });
            let mut __recv = (*__recv.lock().unwrap().as_ref().unwrap()).clone();
            let __result = __recv.load();
            __result
        }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let p_closure_clone = p.clone(); r#try(Arc::new(GoCell::new(Some("two".to_string()))), Arc::new(GoCell::new(Some(Arc::new(move || {
        let _ = ({
        let val = p_closure_clone.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            panic!("type assertion failed")
        } else {
            panic!("type assertion on nil interface")
        }
    });
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
    let mut l: Arc<GoCell<Option<Box<dyn loadInt + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new(boxPtr(Arc::new(GoCell::new(Some(r#box::<i64> { v: Arc::new(GoCell::new(Some(11))), ..Default::default() }))).clone())) as Box<dyn loadInt + Send + Sync>)));
    let (_, mut ok) = ({
        let val = l.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            (Arc::new(GoCell::new(None::<Box<dyn AnonymousInterface18 + Send + Sync>>)), false)
        } else {
            (Arc::new(GoCell::new(None::<Box<dyn AnonymousInterface18 + Send + Sync>>)), false)
        }
    });
    let (_, mut bad) = ({
        let val = l.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            (Arc::new(GoCell::new(None::<Box<dyn AnonymousInterface19 + Send + Sync>>)), false)
        } else {
            (Arc::new(GoCell::new(None::<Box<dyn AnonymousInterface19 + Send + Sync>>)), false)
        }
    });
    println!("{} {}", format!("{}", ok), format!("{}", bad));
    let l_closure_clone = l.clone(); r#try(
        Arc::new(GoCell::new(Some("from interface".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", (*(({
        let val = l_closure_clone.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            panic!("type assertion failed")
        } else {
            panic!("type assertion on nil interface")
        }
    })).lock().unwrap().as_ref().unwrap()).__go_print(false)));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    same_names();
    many_parameters();
}

#[derive(Clone, Default)]
pub struct AnonymousStruct6 {
    pub a: T,
}
impl AnonymousStruct6 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = <T as GoTypeParamFieldClone>::go_type_param_field_clone(&self.a);
        Self {
            a: __go_clone_0_0,
        }
    }
}


impl std::fmt::Display for AnonymousStruct6 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.a.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


pub trait GoAnonymousInterface1: std::fmt::Display + Any {
    fn __go_clone_box_go_anonymous_interface1(&self) -> Box<dyn GoAnonymousInterface1 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_go_anonymous_interface1(&self, other: &(dyn GoAnonymousInterface1 + Send + Sync)) -> bool;
    fn load(&self) -> Arc<GoCell<Option<T>>>;
}

impl Clone for Box<dyn GoAnonymousInterface1 + Send + Sync> {
    fn clone(&self) -> Self {
        GoAnonymousInterface1::__go_clone_box_go_anonymous_interface1(self.as_ref())
    }
}

impl GoValueClone for mine {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}

impl GoTypeParamFieldClone for mine {
    const GO_COPY_KEEPS_HANDLE: bool = false;
    fn go_type_param_field_clone(field: &Arc<GoCell<Option<Self>>>) -> Arc<GoCell<Option<Self>>> {
        let __guard = field.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.go_value_clone())))
    }
}


impl<T: Any + GoTypeParamFieldClone + Send + Sync + 'static> GoValueClone for r#box<T> {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}

impl<T: Any + GoTypeParamFieldClone + Send + Sync + 'static> GoTypeParamFieldClone for r#box<T> {
    const GO_COPY_KEEPS_HANDLE: bool = false;
    fn go_type_param_field_clone(field: &Arc<GoCell<Option<Self>>>) -> Arc<GoCell<Option<Self>>> {
        let __guard = field.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.go_value_clone())))
    }
}


impl<K: Any + GoComparable + GoTypeParamFieldClone + Send + Sync + 'static, V: Any + GoTypeParamFieldClone + Send + Sync + 'static> GoValueClone for pair<K, V> {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}

impl<K: Any + GoComparable + GoTypeParamFieldClone + Send + Sync + 'static, V: Any + GoTypeParamFieldClone + Send + Sync + 'static> GoTypeParamFieldClone for pair<K, V> {
    const GO_COPY_KEEPS_HANDLE: bool = false;
    fn go_type_param_field_clone(field: &Arc<GoCell<Option<Self>>>) -> Arc<GoCell<Option<Self>>> {
        let __guard = field.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.go_value_clone())))
    }
}


impl GoValueClone for holds {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}

impl GoTypeParamFieldClone for holds {
    const GO_COPY_KEEPS_HANDLE: bool = false;
    fn go_type_param_field_clone(field: &Arc<GoCell<Option<Self>>>) -> Arc<GoCell<Option<Self>>> {
        let __guard = field.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.go_value_clone())))
    }
}


impl<T: Any + Send + Sync + 'static> GoValueClone for holdsOf<T> {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}

impl<T: Any + Send + Sync + 'static> GoTypeParamFieldClone for holdsOf<T> {
    const GO_COPY_KEEPS_HANDLE: bool = false;
    fn go_type_param_field_clone(field: &Arc<GoCell<Option<Self>>>) -> Arc<GoCell<Option<Self>>> {
        let __guard = field.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.go_value_clone())))
    }
}


impl<T: Any + GoTypeParamFieldClone + Send + Sync + 'static> GoValueClone for failing<T> {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}

impl<T: Any + GoTypeParamFieldClone + Send + Sync + 'static> GoTypeParamFieldClone for failing<T> {
    const GO_COPY_KEEPS_HANDLE: bool = false;
    fn go_type_param_field_clone(field: &Arc<GoCell<Option<Self>>>) -> Arc<GoCell<Option<Self>>> {
        let __guard = field.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.go_value_clone())))
    }
}
