use go2rust_stdlib_stubs::*;

use crate::{
    GoArrayElemMutRef,
    GoArrayElemPtr,
    GoArrayElemRef,
    GoAtomicPointer,
    GoFuncValue,
    GoNilAny,
    GoPtr,
    GoReflectBoolGetter,
    GoReflectBoolSetter,
    GoReflectField,
    GoReflectStructTag,
    GoReflectType,
    GoReflectValue,
    GoSliceElemMutRef,
    GoSliceElemPtr,
    GoSliceElemRef,
    format_any,
    format_slice,
    format_slice_values,
    format_slice_wrapped,
    go_any_clone,
    go_any_eq,
    go_any_handle_copy,
    go_any_store,
    go_any_try_clone,
    go_format_any_pointer,
    go_recover,
    go_reflect_tag_get,
    go_restore_panic_hook,
    go_resume_unrecovered_panic,
    go_runtime_error_text,
    go_silence_panic_hook,
    go_store_panic_payload,
    go_take_panic_payload,
};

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
#[derive(Default)]
pub struct wide<T: Any + Send + Sync + 'static> {
    pub v: Arc<GoCell<Option<T>>>,
}

impl<T: Any + GoTypeParamFieldClone + Send + Sync + 'static> wide<T> {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = <T as GoTypeParamFieldClone>::go_type_param_field_clone(&self.v);
        Self {
            v: __go_clone_0_0,
        }
    }
}

impl<T: Any + Send + Sync + 'static> Clone for wide<T> {
    fn clone(&self) -> Self {
        Self {
            v: self.v.clone(),
        }
    }
}

impl<T: Any + Send + Sync + 'static> std::fmt::Display for wide<T> where T: std::fmt::Display {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.v.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


pub trait fifteen: std::fmt::Display + Any {
    fn __go_clone_box_fifteen(&self) -> Box<dyn fifteen + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_fifteen(&self, other: &(dyn fifteen + Send + Sync)) -> bool;
    fn fifteen(&self, a: Arc<GoCell<Option<T>>>, b: Arc<GoCell<Option<T>>>, c: Arc<GoCell<Option<T>>>, d: Arc<GoCell<Option<T>>>, e: Arc<GoCell<Option<T>>>, f: Arc<GoCell<Option<T>>>, g: Arc<GoCell<Option<T>>>, h: Arc<GoCell<Option<T>>>, i: Arc<GoCell<Option<T>>>, j: Arc<GoCell<Option<T>>>, k: Arc<GoCell<Option<T>>>, l: Arc<GoCell<Option<T>>>, m: Arc<GoCell<Option<T>>>, n: Arc<GoCell<Option<T>>>, o: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<T>>>;
}

impl Clone for Box<dyn fifteen + Send + Sync> {
    fn clone(&self) -> Self {
        fifteen::__go_clone_box_fifteen(self.as_ref())
    }
}

impl<T: Any + GoValueClone + GoTypeParamFieldClone + Send + Sync + 'static> wide<T> {
    pub fn fifteen(&self, a: Arc<GoCell<Option<T>>>, b: Arc<GoCell<Option<T>>>, c: Arc<GoCell<Option<T>>>, d: Arc<GoCell<Option<T>>>, e: Arc<GoCell<Option<T>>>, f: Arc<GoCell<Option<T>>>, g: Arc<GoCell<Option<T>>>, h: Arc<GoCell<Option<T>>>, i: Arc<GoCell<Option<T>>>, j: Arc<GoCell<Option<T>>>, k: Arc<GoCell<Option<T>>>, l: Arc<GoCell<Option<T>>>, m: Arc<GoCell<Option<T>>>, n: Arc<GoCell<Option<T>>>, o: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<T>>> {
        o2::<T>(self.v.clone(), n.clone())
    }
}

pub fn o2<T: Any + GoValueClone + Send + Sync + 'static>(a: Arc<GoCell<Option<T>>>, b: Arc<GoCell<Option<T>>>) -> Arc<GoCell<Option<T>>> {
    b.clone()
}

pub fn one() -> (Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>, Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) {
    type T = AnonymousStruct1;
    type holder = AnonymousStruct2;
    (
        { let __arg_value = Arc::new(GoCell::new(Some(Box::new({
            let __owner = Arc::new(GoCell::new(Some(holder { ..Default::default() })));
            let __embedded = { let __owner_guard = __owner.lock().unwrap(); __owner_guard.as_ref().unwrap().r#box.clone() };
            let __embedded_key = { let __embedded_guard = __embedded.lock().unwrap(); __embedded_guard.as_ref().map(|__v| __v as *const _ as usize).unwrap_or(0) };
            go_register_embedded_owner(__embedded_key, __owner.clone());
            __owner
        }.clone()) as Box<dyn Any + Send + Sync>))); __arg_value },
        Arc::new(GoCell::new(Some(Box::new(example_gen::r#mod::Empty::<T> { ..Default::default() }) as Box<dyn Any + Send + Sync>)))
    )
}

pub fn two(v: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> (bool, bool, bool) {
    type T = AnonymousStruct1;
    let (_, mut a) = ({
        let val = v.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            (Arc::new(GoCell::new(None::<Box<dyn GoAnonymousInterface1 + Send + Sync>>)), false)
        } else {
            (Arc::new(GoCell::new(None::<Box<dyn GoAnonymousInterface1 + Send + Sync>>)), false)
        }
    });
    let (_, mut b) = ({
        let val = v.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            (Arc::new(GoCell::new(None::<Box<dyn GoAnonymousInterface2 + Send + Sync>>)), false)
        } else {
            (Arc::new(GoCell::new(None::<Box<dyn GoAnonymousInterface2 + Send + Sync>>)), false)
        }
    });
    let (_, mut c) = ({
        let val = v.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<example_gen::r#mod::Empty<T>>() {
                (Arc::new(GoCell::new(Some(typed_val.__go_value_clone()))), true)
            } else {
                (Arc::new(GoCell::new(Some(Default::default()))), false)
            }
        } else {
            (Arc::new(GoCell::new(Some(Default::default()))), false)
        }
    });
    (a, b, c)
}

pub fn three() -> (Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>, Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>, Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> (bool, bool, bool) + Send + Sync>>>>) {
    {
        type T = AnonymousStruct3;
        let _ = T { ..Default::default() };
    }
    {
        type T = AnonymousStruct1;
        type holder = AnonymousStruct2;
        return (
            { let __arg_value = Arc::new(GoCell::new(Some(Box::new({
                let __owner = Arc::new(GoCell::new(Some(holder { ..Default::default() })));
                let __embedded = { let __owner_guard = __owner.lock().unwrap(); __owner_guard.as_ref().unwrap().r#box.clone() };
                let __embedded_key = { let __embedded_guard = __embedded.lock().unwrap(); __embedded_guard.as_ref().map(|__v| __v as *const _ as usize).unwrap_or(0) };
                go_register_embedded_owner(__embedded_key, __owner.clone());
                __owner
            }.clone()) as Box<dyn Any + Send + Sync>))); __arg_value },
            Arc::new(GoCell::new(Some(Box::new(example_gen::r#mod::Empty::<T> { ..Default::default() }) as Box<dyn Any + Send + Sync>))),
            { let __arg_value = Arc::new(GoCell::new(Some(Arc::new(move |v: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>| -> (bool, bool, bool) {
        let (_, mut a) = ({
        let val = v.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            (Arc::new(GoCell::new(None::<Box<dyn GoAnonymousInterface1 + Send + Sync>>)), false)
        } else {
            (Arc::new(GoCell::new(None::<Box<dyn GoAnonymousInterface1 + Send + Sync>>)), false)
        }
    });
        let (_, mut b) = ({
        let val = v.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            (Arc::new(GoCell::new(None::<Box<dyn GoAnonymousInterface2 + Send + Sync>>)), false)
        } else {
            (Arc::new(GoCell::new(None::<Box<dyn GoAnonymousInterface2 + Send + Sync>>)), false)
        }
    });
        let (_, mut c) = ({
        let val = v.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<example_gen::r#mod::Empty<T>>() {
                (Arc::new(GoCell::new(Some(typed_val.__go_value_clone()))), true)
            } else {
                (Arc::new(GoCell::new(Some(Default::default()))), false)
            }
        } else {
            (Arc::new(GoCell::new(Some(Default::default()))), false)
        }
    });
        (a, b, c)
    }) as Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> (bool, bool, bool) + Send + Sync>))); __arg_value }
        );
    }
}

pub fn same_names() {
    let mut r#as = Arc::new(GoCell::new(Some(vec![
        { let __any_holder = example_a_p::named().clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } },
        { let __any_holder = example_a_p::shape().clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } },
        { let __any_holder = example_a_p::hidden().clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } },
        { let __any_holder = example_a_p::iface().clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } },
        { let __any_holder = example_a_p::empty().clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } },
        { let __any_holder = example_a_p::nested().clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } },
    ])));
    let mut bs = Arc::new(GoCell::new(Some(vec![
        { let __any_holder = example_b_p::named().clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } },
        { let __any_holder = example_b_p::shape().clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } },
        { let __any_holder = example_b_p::hidden().clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } },
        { let __any_holder = example_b_p::iface().clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } },
        { let __any_holder = example_b_p::empty().clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } },
        { let __any_holder = example_b_p::nested().clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } },
    ])));
    for __range_index in 0..(({ let __range_holder = r#as.clone(); let __range_guard = __range_holder.lock().unwrap(); __range_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) })) {
        let i = __range_index as i64;
        println!("{} {} {}", format!("{}", i), format!("{}", "a in a".to_string()), format!("{}", format_slice(&example_a_p::is(Arc::new(GoCell::new(Some({ let __idx = (i) as usize; let __seq_holder = r#as.clone(); let __seq_guard = __seq_holder.lock().unwrap(); go_any_clone(__seq_guard.as_ref().map(Vec::as_slice).unwrap_or(&[])[__idx].as_ref()) })))))));
        println!("{} {} {}", format!("{}", i), format!("{}", "a in b".to_string()), format!("{}", format_slice(&example_b_p::is(Arc::new(GoCell::new(Some({ let __idx = (i) as usize; let __seq_holder = r#as.clone(); let __seq_guard = __seq_holder.lock().unwrap(); go_any_clone(__seq_guard.as_ref().map(Vec::as_slice).unwrap_or(&[])[__idx].as_ref()) })))))));
        println!("{} {} {}", format!("{}", i), format!("{}", "b in a".to_string()), format!("{}", format_slice(&example_a_p::is(Arc::new(GoCell::new(Some({ let __idx = (i) as usize; let __seq_holder = bs.clone(); let __seq_guard = __seq_holder.lock().unwrap(); go_any_clone(__seq_guard.as_ref().map(Vec::as_slice).unwrap_or(&[])[__idx].as_ref()) })))))));
        println!("{} {} {}", format!("{}", i), format!("{}", "b in b".to_string()), format!("{}", format_slice(&example_b_p::is(Arc::new(GoCell::new(Some({ let __idx = (i) as usize; let __seq_holder = bs.clone(); let __seq_guard = __seq_holder.lock().unwrap(); go_any_clone(__seq_guard.as_ref().map(Vec::as_slice).unwrap_or(&[])[__idx].as_ref()) })))))));
    }
    println!("{} {}", format!("{}", {
        let __recv = Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("interface {}".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(20)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) })));
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).implements(
            reflect::type_for::<Box<dyn example_a_p::r#mod::Loads + Send + Sync>>(),
        );
        __result
    }), format!("{}", {
        let __recv = Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("interface {}".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(20)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) })));
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).implements(
            reflect::type_for::<Box<dyn example_b_p::r#mod::Loads + Send + Sync>>(),
        );
        __result
    }));
    let (mut h, mut e) = one();
    let (mut __go_mv_1_0, mut __go_mv_1_1, mut __go_mv_1_2) = two(go_any_handle_copy(&h));
    println!("{} {} {}", format!("{}", __go_mv_1_0), format!("{}", __go_mv_1_1), format!("{}", __go_mv_1_2));
    let (mut __go_mv_2_0, mut __go_mv_2_1, mut __go_mv_2_2) = two(go_any_handle_copy(&e));
    println!("{} {} {}", format!("{}", __go_mv_2_0), format!("{}", __go_mv_2_1), format!("{}", __go_mv_2_2));
    let (mut h3, mut e3, mut is) = three();
    let mut is = Arc::new(GoCell::new(GoFuncValue::go_func_value(&is)));
    let (mut __go_mv_3_0, mut __go_mv_3_1, mut __go_mv_3_2) = {
        let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> (bool, bool, bool) + Send + Sync> = is.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            go_any_handle_copy(&h3)
        )
    };
    println!("{} {} {}", format!("{}", __go_mv_3_0), format!("{}", __go_mv_3_1), format!("{}", __go_mv_3_2));
    let (mut __go_mv_4_0, mut __go_mv_4_1, mut __go_mv_4_2) = {
        let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> (bool, bool, bool) + Send + Sync> = is.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            go_any_handle_copy(&e3)
        )
    };
    println!("{} {} {}", format!("{}", __go_mv_4_0), format!("{}", __go_mv_4_1), format!("{}", __go_mv_4_2));
    let (mut __go_mv_5_0, mut __go_mv_5_1, mut __go_mv_5_2) = {
        let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> (bool, bool, bool) + Send + Sync> = is.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            go_any_handle_copy(&h)
        )
    };
    println!("{} {} {}", format!("{}", __go_mv_5_0), format!("{}", __go_mv_5_1), format!("{}", __go_mv_5_2));
    let (mut __go_mv_6_0, mut __go_mv_6_1, mut __go_mv_6_2) = {
        let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> (bool, bool, bool) + Send + Sync> = is.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            go_any_handle_copy(&e)
        )
    };
    println!("{} {} {}", format!("{}", __go_mv_6_0), format!("{}", __go_mv_6_1), format!("{}", __go_mv_6_2));
    let (mut __go_mv_7_0, mut __go_mv_7_1, mut __go_mv_7_2) = two(go_any_handle_copy(&h3));
    println!("{} {} {}", format!("{}", __go_mv_7_0), format!("{}", __go_mv_7_1), format!("{}", __go_mv_7_2));
    println!("{} {}", format!("{}", go_any_eq(&e, &e3)), format!("{}", go_any_eq(&e, &e)));
}

pub fn many_parameters() {
    let mut w = Arc::new(GoCell::new(Some(Box::new(wide::<i64> { v: Arc::new(GoCell::new(Some(1))), ..Default::default() }) as Box<dyn Any + Send + Sync>)));
    let (mut f, mut ok) = ({
        let val = w.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            (Arc::new(GoCell::new(None::<Box<dyn fifteen + Send + Sync>>)), false)
        } else {
            (Arc::new(GoCell::new(None::<Box<dyn fifteen + Send + Sync>>)), false)
        }
    });
    println!("{} {}", format!("{}", ok), format!("{}", { let __recv = (*f.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.fifteen(
        Arc::new(GoCell::new(Some(1))),
        Arc::new(GoCell::new(Some(2))),
        Arc::new(GoCell::new(Some(3))),
        Arc::new(GoCell::new(Some(4))),
        Arc::new(GoCell::new(Some(5))),
        Arc::new(GoCell::new(Some(6))),
        Arc::new(GoCell::new(Some(7))),
        Arc::new(GoCell::new(Some(8))),
        Arc::new(GoCell::new(Some(9))),
        Arc::new(GoCell::new(Some(10))),
        Arc::new(GoCell::new(Some(11))),
        Arc::new(GoCell::new(Some(12))),
        Arc::new(GoCell::new(Some(13))),
        Arc::new(GoCell::new(Some(14))),
        Arc::new(GoCell::new(Some(15))),
    ); __result }));
    { let (__tmp_0, __tmp_1) = ({
        let val = w.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            (Arc::new(GoCell::new(None::<Box<dyn fifteen + Send + Sync>>)), false)
        } else {
            (Arc::new(GoCell::new(None::<Box<dyn fifteen + Send + Sync>>)), false)
        }
    }); ok = __tmp_1; };
    println!("{}", format!("{}", ok));
    println!("{} {}", format!("{}", {
        let __recv = Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("interface {}".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(20)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) })));
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).implements(
            reflect::type_for::<Box<dyn fifteen + Send + Sync>>(),
        );
        __result
    }), format!("{}", {
        let __recv = Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("interface {}".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(20)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) })));
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).implements(
            reflect::type_for::<Box<dyn fifteen + Send + Sync>>(),
        );
        __result
    }));
}

#[derive(Debug, Clone)]
pub struct AnonymousStruct1 {
    pub a: Arc<GoCell<Option<i64>>>,
}
impl AnonymousStruct1 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.a.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            a: __go_clone_0_0,
        }
    }
}


impl Default for AnonymousStruct1 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            a: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for AnonymousStruct1 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.a.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Clone)]
pub struct AnonymousStruct2 {
    pub r#box: Arc<GoCell<Option<example_gen::r#mod::Box_<T>>>>,
}
impl PartialEq for AnonymousStruct2 {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.r#box.lock().unwrap().as_ref().cloned() }; let __right = { other.r#box.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}
impl AnonymousStruct2 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.r#box.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        Self {
            r#box: __go_clone_0_0,
        }
    }
}

impl AnonymousStruct2 {
    pub fn load(&self) -> Arc<GoCell<Option<T>>> {
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.load()
    }

    pub fn with(&self, _arg0: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<T>>>, Arc<GoCell<Option<Vec<T>>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> + Send + Sync>>>>) -> Arc<GoCell<Option<Vec<T>>>> {
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.with(_arg0)
    }
}


impl Default for AnonymousStruct2 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(Default::default())));
        Self {
            r#box: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for AnonymousStruct2 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.r#box.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Debug, Clone)]
pub struct AnonymousStruct3 {
    pub b: Arc<GoCell<Option<String>>>,
}
impl PartialEq for AnonymousStruct3 {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.b.lock().unwrap().as_ref().cloned() }; let __right = { other.b.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}
impl AnonymousStruct3 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.b.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            b: __go_clone_0_0,
        }
    }
}


impl Default for AnonymousStruct3 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        Self {
            b: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for AnonymousStruct3 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.b.lock().unwrap().as_ref().unwrap()));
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

pub trait GoAnonymousInterface2: std::fmt::Display + Any {
    fn __go_clone_box_go_anonymous_interface2(&self) -> Box<dyn GoAnonymousInterface2 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_go_anonymous_interface2(&self, other: &(dyn GoAnonymousInterface2 + Send + Sync)) -> bool;
    fn make(&self) -> Arc<GoCell<Option<T>>>;
}

impl Clone for Box<dyn GoAnonymousInterface2 + Send + Sync> {
    fn clone(&self) -> Self {
        GoAnonymousInterface2::__go_clone_box_go_anonymous_interface2(self.as_ref())
    }
}

impl<T: Any + GoTypeParamFieldClone + Send + Sync + 'static> GoValueClone for wide<T> {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}

impl<T: Any + GoTypeParamFieldClone + Send + Sync + 'static> GoTypeParamFieldClone for wide<T> {
    const GO_COPY_KEEPS_HANDLE: bool = false;
    fn go_type_param_field_clone(field: &Arc<GoCell<Option<Self>>>) -> Arc<GoCell<Option<Self>>> {
        let __guard = field.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.go_value_clone())))
    }
}
