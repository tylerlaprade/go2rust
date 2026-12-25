use go2rust_stdlib_stubs::*;

use crate::{
    GoFuncValue,
    go_any_clone,
    go_any_try_clone,
    go_recover,
    go_restore_panic_hook,
    go_resume_unrecovered_panic,
    go_runtime_error_text,
    go_silence_panic_hook,
    go_store_panic_payload,
    go_take_panic_payload,
};

use std::any::Any;
use std::cell::{RefCell};
use std::fmt::{Display, Formatter};
use std::sync::{Arc};

#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
#[derive(Debug, Clone)]
pub struct runner {
    pub name: Arc<GoCell<Option<String>>>,
}

impl runner {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.name.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            name: __go_clone_0_0,
        }
    }
}


impl Default for runner {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        Self {
            name: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for runner {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.name.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


impl runner {
    pub fn through_method(&self, f: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) {
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
    }
}

pub fn through_method__int(f: Arc<GoCell<Option<Arc<dyn Fn() -> i64 + Send + Sync>>>>) -> i64 {
    let mut v = {
        let __f: Arc<dyn Fn() -> i64 + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    };
    v
}

pub fn plainly(f: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) {
    through_method_plain(Arc::new(GoCell::new({ let __func_value = (*f.lock().unwrap()).clone(); __func_value })));
}

pub fn through_method_plain(f: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) {
    {
        let __f: Arc<dyn Fn() -> () + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    };
}

pub fn run_defers(f: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) {
    {
        let __f: Arc<dyn Fn() -> () + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    };
}

pub fn run_defers_panicking__int(f: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>, v: Arc<GoCell<Option<i64>>>) -> i64 {
    {
        let __f: Arc<dyn Fn() -> () + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    };
    return { let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v };
}

pub fn run_defers_exiting(f: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) {
    {
        let __f: Arc<dyn Fn() -> () + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    };
}

pub fn run_defers_at_return(f: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let f_defer_captured = Arc::new(GoCell::new((*f.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = f_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
    }));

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

impl GoValueClone for runner {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
