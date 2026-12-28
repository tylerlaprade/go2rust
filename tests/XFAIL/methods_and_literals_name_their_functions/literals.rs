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

use crate::{name, show};

use std::any::Any;
use std::cell::{RefCell};
use std::error::Error as StdError;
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
#[derive(Clone, Default)]
pub struct bag {
    pub f: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>,
}

impl bag {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.f.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            f: __go_clone_0_0,
        }
    }
}

impl std::fmt::Display for bag {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", "<func>");
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


pub(crate) static pkg: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Arc<dyn Fn() -> i64 + Send + Sync>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));


fn __go_init_globals() {
    self::__go_zero_globals();
    self::__go_init_order_0();
}


pub(crate) fn __go_zero_globals() {
}


pub(crate) fn __go_init_order_0() {
    *pkg.lock().unwrap() = Some(Arc::new(move || -> i64 {
        7
    }) as Arc<dyn Fn() -> i64 + Send + Sync>);
}


pub fn plain() {
}

pub fn gen__int() -> Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>> {
    return Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut t: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
        println!("{}", format!("{}", { let __v = (*t.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)));
}

pub fn literals() {
    let mut n = Arc::new(GoCell::new(Some(3i64)));
    name(
        Arc::new(GoCell::new(Some("literal".to_string()))),
        Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", "x".to_string()));
    }) as Arc<dyn Fn() -> () + Send + Sync>))).clone()) as Box<dyn Any + Send + Sync>)))
    );
    let n_closure_clone = n.clone(); name(
        Arc::new(GoCell::new(Some("capturing".to_string()))),
        Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", { let __v = (*n_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    }) as Arc<dyn Fn() -> () + Send + Sync>))).clone()) as Box<dyn Any + Send + Sync>)))
    );
    name(Arc::new(GoCell::new(Some("empty".to_string()))), Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(Arc::new(move || {
    }) as Arc<dyn Fn() -> () + Send + Sync>))).clone()) as Box<dyn Any + Send + Sync>))));
    name(Arc::new(GoCell::new(Some("empty two".to_string()))), Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(Arc::new(move || {
    }) as Arc<dyn Fn() -> () + Send + Sync>))).clone()) as Box<dyn Any + Send + Sync>))));
    name(Arc::new(GoCell::new(Some("package".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new(GoFuncValue::go_func_value(&(*pkg.lock().unwrap()))))) as Box<dyn Any + Send + Sync>; __arg_value }))));
    name(
        Arc::new(GoCell::new(Some("generic".to_string()))),
        Arc::new(GoCell::new(Some(Box::new(gen__int().clone()) as Box<dyn Any + Send + Sync>)))
    );
    name(Arc::new(GoCell::new(Some("generic function".to_string()))), Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(Arc::new(move || -> Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>> { gen__int() }) as Arc<dyn Fn() -> Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>> + Send + Sync>)))) as Box<dyn Any + Send + Sync>))));
    let mut b = Arc::new(GoCell::new(Some(bag {
        f: Arc::new(GoCell::new(Some(Arc::new(move || { plain() }) as Arc<dyn Fn() -> () + Send + Sync>))),
        ..Default::default()
    })));
    show(
        Arc::new(GoCell::new(Some("field".to_string()))),
        Arc::new(GoCell::new(Some({
            let __recv = {
                let __recv = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") })));
                let __result = (*__recv.lock().unwrap().as_ref().unwrap()).field(
                    0,
                );
                __result
            };
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).pointer();
            __result
        })))
    );
    let mut n_closure_clone = n.clone(); show(
        Arc::new(GoCell::new(Some("field literal".to_string()))),
        Arc::new(GoCell::new(Some({
            let __recv = {
                let __recv = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") })));
                let __result = (*__recv.lock().unwrap().as_ref().unwrap()).field(
                    0,
                );
                __result
            };
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).pointer();
            __result
        })))
    );
    name(
        Arc::new(GoCell::new(Some("recovering".to_string()))),
        Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(Arc::new(move || {
        go_recover();
    }) as Arc<dyn Fn() -> () + Send + Sync>))).clone()) as Box<dyn Any + Send + Sync>)))
    );
    print!("{}\n", {
        let __tmp_x = {
            let __recv = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") })));
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).pointer();
            __result
        };
        let __tmp_y = {
            let __recv = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") })));
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).pointer();
            __result
        };
        __tmp_x == __tmp_y
    });
}

pub(crate) fn __go_init_functions() {
}


pub(crate) fn __go_init_all_literals() {
    static __GO_INIT_ONCE: std::sync::Once = std::sync::Once::new();
    __GO_INIT_ONCE.call_once(|| {
        self::__go_init_globals();
    });
}


impl GoValueClone for bag {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
