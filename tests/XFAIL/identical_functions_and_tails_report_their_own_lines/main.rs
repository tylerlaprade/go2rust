#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
include!("__go2rust_helpers.rs");
mod same;
mod tail;
use same::*;
use tail::*;

use std::collections::BTreeMap;
use std::error::Error as StdError;
use std::fmt::{Display, Formatter};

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
    pub fn caller<T0>(_arg0: T0) -> (usize, Arc<GoCell<Option<String>>>, i64, bool) {
        panic!("caller bridge: generic stub function body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }

    pub fn callers<T0, T1>(_arg0: T0, _arg1: T1) -> i64 {
        panic!("callers bridge: generic stub function body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }

    pub fn callers_frames<T0>(_arg0: T0) -> Arc<GoCell<Option<runtime_Frames>>> {
        panic!("callers_frames bridge: generic stub function body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
}


#[derive(Debug, Clone, Default)]
pub struct pair {
    pub a: Arc<GoCell<Option<pair>>>,
    pub b: Arc<GoCell<Option<pair>>>,
}

impl pair {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.a.clone();
        let __go_clone_0_1 = self.b.clone();
        Self {
            a: __go_clone_0_0,
            b: __go_clone_0_1,
        }
    }
}

impl std::fmt::Display for pair {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", { let __guard = self.a.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        let __go_fmt_1 = format!("{}", { let __guard = self.b.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


///go:noinline
pub fn r#where(s: Arc<GoCell<Option<String>>>) {
    let (_, _, mut line, _) = runtime::caller(1);
    println!("{} {}", format!("{}", { let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", line));
}

///go:noinline
pub fn index(xs: Arc<GoCell<Option<Vec<i64>>>>, ys: Arc<GoCell<Option<Vec<i64>>>>, k: Arc<GoCell<Option<String>>>, i: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut xs = Arc::new(GoCell::new((*xs.lock().unwrap()).clone()));
    let mut ys = Arc::new(GoCell::new((*ys.lock().unwrap()).clone()));
    if { let __tmp_x = ({ let __v = (*k.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = "a".to_string(); __tmp_x == __tmp_y } {
        return { let __seq = { let __seq_holder = xs.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
    }
    if { let __tmp_x = ({ let __v = (*k.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = "b".to_string(); __tmp_x == __tmp_y } {
        return { let __seq = { let __seq_holder = ys.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
    }
    return { let __seq = { let __seq_holder = xs.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x + __tmp_y }) as usize].clone() };
}

///go:noinline
pub fn throw(k: Arc<GoCell<Option<String>>>) {
    { let _switch_val = ({ let __v = (*k.lock().unwrap().as_ref().unwrap()).clone(); __v });
    if _switch_val == ("a".to_string()) {
            std::panic::panic_any(Box::new("same".to_string()) as Box<dyn Any + Send + Sync>);
        } else if _switch_val == ("b".to_string()) {
            std::panic::panic_any(Box::new("same".to_string()) as Box<dyn Any + Send + Sync>);
        } else if _switch_val == ("c".to_string()) {
            std::panic::panic_any(Box::new({ let __v = Arc::new(GoCell::new(Some(format!("{}{}", format!("{}", "other".to_string()), format!("{}", { let __v = (*k.lock().unwrap().as_ref().unwrap()).clone(); __v }))))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }) as Box<dyn Any + Send + Sync>);
        }
    }
}

///go:noinline
pub fn null(p: Arc<GoCell<Option<pair>>>, k: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<pair>>> {
    if { let __tmp_x = ({ let __v = (*k.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = "a".to_string(); __tmp_x == __tmp_y } {
        return (*{ let __base = (*p.lock().unwrap().as_ref().unwrap()).a.clone(); __base }.lock().unwrap().as_ref().unwrap()).a.clone();
    }
    if { let __tmp_x = ({ let __v = (*k.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = "b".to_string(); __tmp_x == __tmp_y } {
        return (*{ let __base = (*p.lock().unwrap().as_ref().unwrap()).b.clone(); __base }.lock().unwrap().as_ref().unwrap()).b.clone();
    }
    (*{ let __base = (*p.lock().unwrap().as_ref().unwrap()).a.clone(); __base }.lock().unwrap().as_ref().unwrap()).b.clone()
}

///go:noinline
pub fn divide(k: Arc<GoCell<Option<String>>>, x: Arc<GoCell<Option<i64>>>, y: Arc<GoCell<Option<i64>>>) -> i64 {
    if { let __tmp_x = ({ let __v = (*k.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = "a".to_string(); __tmp_x == __tmp_y } {
        return { let __tmp_x = { let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*y.lock().unwrap().as_ref().unwrap()).clone(); __v }; i64::wrapping_div(__tmp_x, __tmp_y) };
    }
    if { let __tmp_x = ({ let __v = (*k.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = "b".to_string(); __tmp_x == __tmp_y } {
        return { let __tmp_x = { let __v = (*y.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = ({ let __tmp_x = { let __v = (*y.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __tmp_x = 0; let __tmp_y = { let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x * __tmp_y }; __tmp_x + __tmp_y }); i64::wrapping_div(__tmp_x, __tmp_y) };
    }
    return { let __tmp_x = { let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*y.lock().unwrap().as_ref().unwrap()).clone(); __v }; i64::wrapping_rem(__tmp_x, __tmp_y) };
}

///go:noinline
pub fn write(m: Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>, n: Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>, k: Arc<GoCell<Option<String>>>) {
    if { let __tmp_x = ({ let __v = (*k.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = "a".to_string(); __tmp_x == __tmp_y } {
        { let __map_key = ({ let __v = (*k.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __map_value = Arc::new(GoCell::new(Some(1))); (*m.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    } else if { let __tmp_x = ({ let __v = (*k.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = "b".to_string(); __tmp_x == __tmp_y } {
        { let __map_key = ({ let __v = (*k.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __map_value = Arc::new(GoCell::new(Some(1))); (*n.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    } else {
        { let __map_key = "c".to_string(); let __map_value = Arc::new(GoCell::new(Some(2))); (*m.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    }
}

///go:noinline
pub fn convert(v: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>, k: Arc<GoCell<Option<String>>>) -> i64 {
    if { let __tmp_x = ({ let __v = (*k.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = "a".to_string(); __tmp_x == __tmp_y } {
        return ({
        let val = v.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            any_val.downcast_ref::<i64>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(&**any_val), "int")).clone()
        } else {
            panic!("interface conversion: {} is nil, not {}", "interface {}", "int")
        }
    });
    }
    if { let __tmp_x = ({ let __v = (*k.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = "b".to_string(); __tmp_x == __tmp_y } {
        return { let __tmp_x = ({
        let val = v.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            any_val.downcast_ref::<i64>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(&**any_val), "int")).clone()
        } else {
            panic!("interface conversion: {} is nil, not {}", "interface {}", "int")
        }
    }); let __tmp_y = 1; __tmp_x + __tmp_y };
    }
    return { let __tmp_x = ({
        let val = v.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            any_val.downcast_ref::<i64>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(&**any_val), "int")).clone()
        } else {
            panic!("interface conversion: {} is nil, not {}", "interface {}", "int")
        }
    }); let __tmp_y = 2; __tmp_x * __tmp_y };
}

///go:noinline
pub fn call(k: Arc<GoCell<Option<String>>>) {
    if { let __tmp_x = ({ let __v = (*k.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = "a".to_string(); __tmp_x == __tmp_y } {
        r#where(Arc::new(GoCell::new(Some("call".to_string()))));
    } else if { let __tmp_x = ({ let __v = (*k.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = "b".to_string(); __tmp_x == __tmp_y } {
        r#where(Arc::new(GoCell::new(Some("call".to_string()))));
    } else {
        r#where(Arc::new(GoCell::new(Some("call".to_string()))));
    }
}

///go:noinline
pub fn slice(xs: Arc<GoCell<Option<Vec<i64>>>>, k: Arc<GoCell<Option<String>>>, i: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<Vec<i64>>>> {
    let mut xs = Arc::new(GoCell::new((*xs.lock().unwrap()).clone()));
    if { let __tmp_x = ({ let __v = (*k.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = "a".to_string(); __tmp_x == __tmp_y } {
        return Arc::new(GoCell::new(Some({
            let __seq_holder = xs.clone();
            let __seq_guard = __seq_holder.lock().unwrap();
            let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
            let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
            std::mem::drop(__seq_guard);
            let __low = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __high = __seq.len();
            let __max = __source_cap;
            __seq.reslice3_zeroed(__low, __high, __max)
        })));
    }
    if { let __tmp_x = ({ let __v = (*k.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = "b".to_string(); __tmp_x == __tmp_y } {
        return Arc::new(GoCell::new(Some({
            let __seq_holder = xs.clone();
            let __seq_guard = __seq_holder.lock().unwrap();
            let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
            let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
            std::mem::drop(__seq_guard);
            let __low = 0;
            let __high = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __max = __source_cap;
            __seq.reslice3_zeroed(__low, __high, __max)
        })));
    }
    return Arc::new(GoCell::new(Some({
        let __seq_holder = xs.clone();
        let __seq_guard = __seq_holder.lock().unwrap();
        let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
        let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
        std::mem::drop(__seq_guard);
        let __low = (1) as usize;
        let __high = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
        let __max = __source_cap;
        __seq.reslice3_zeroed(__low, __high, __max)
    })));
}

pub fn r#try(name: Arc<GoCell<Option<String>>>, k: Arc<GoCell<Option<String>>>, f: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let k_defer_captured = k.clone(); let name_defer_captured = name.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || -> () {
        let mut r = go_recover();
        if { let __nil_result = (*r.lock().unwrap()).as_ref().map_or(true, |__any| (**__any).is::<GoNilAny>()); __nil_result } {
        return;
    }
        let mut pcs = Arc::new(GoCell::new(Some(vec![0usize; (20) as usize])));
        let mut frames = runtime::callers_frames(Arc::new(GoCell::new(Some({
            let __seq_holder = pcs.clone();
            let __seq_guard = __seq_holder.lock().unwrap();
            let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
            let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
            std::mem::drop(__seq_guard);
            let __low = 0;
            let __high = (runtime::callers(1, pcs.clone())) as usize;
            let __max = __source_cap;
            __seq.reslice3_zeroed(__low, __high, __max)
        }))));
        loop {
        let (mut f, mut more) = { let __recv = frames.clone(); let __recv_ptr: *mut runtime_Frames = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut runtime_Frames }; let __result = unsafe { &mut *__recv_ptr }.next(); __result };
        if { let __tmp_x = (({ let __len = (*(*f.lock().unwrap().as_ref().unwrap()).function.lock().unwrap().as_ref().unwrap()).len(); __len }) as i64); let __tmp_y = 5; __tmp_x > __tmp_y } && { let __tmp_x = (*Arc::new(GoCell::new(Some({ let __s = &((*(*f.lock().unwrap().as_ref().unwrap()).function.lock().unwrap().as_ref().unwrap()).clone()); let __high = (5) as usize; __s[..__high].to_string() }))).lock().unwrap().as_ref().unwrap()).clone(); let __tmp_y = "main.".to_string(); __tmp_x == __tmp_y } && { let __tmp_x = { let __selector_holder = (*f.lock().unwrap().as_ref().unwrap()).function.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; let __tmp_y = "main.try.func1".to_string(); __tmp_x != __tmp_y } {
        println!("{} {} {} {}", format!("{}", { let __v = (*name_defer_captured.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*k_defer_captured.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", (*{ let __field = (*f.lock().unwrap().as_ref().unwrap()).function.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", (*{ let __field = (*f.lock().unwrap().as_ref().unwrap()).line.clone(); __field }.lock().unwrap().as_ref().unwrap())));
        return;
    }
        if !more {
        return;
    }
    }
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
    let mut n = Arc::new(GoCell::new(Some(({ let __len = ({ let __len_target = { let __field = go_os_args().clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len }) as i64)));
    others(Arc::new(GoCell::new(Some({ let __arg_holder = n.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
    tails(Arc::new(GoCell::new(Some({ let __arg_holder = n.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
    for k in &vec!["a".to_string(), "b".to_string(), "c".to_string()] {
        let k_closure_clone = k.clone(); let n_closure_clone = n.clone(); r#try(
            Arc::new(GoCell::new(Some("index".to_string()))),
            Arc::new(GoCell::new(Some(k_closure_clone.clone()))),
            Arc::new(GoCell::new(Some({ let k_closure_clone_closure_clone = k_closure_clone.clone(); Arc::new(move || {
        index(
            Arc::new(GoCell::new(Some(vec![1i64]))),
            Arc::new(GoCell::new(Some(vec![2i64]))),
            Arc::new(GoCell::new(Some(k_closure_clone_closure_clone.clone()))),
            Arc::new(GoCell::new(Some({ let __tmp_x = 4; let __tmp_y = { let __v = (*n_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y })))
        );
    }) as Arc<dyn Fn() -> () + Send + Sync> })))
        );
        let k_closure_clone = k.clone(); r#try(
            Arc::new(GoCell::new(Some("throw".to_string()))),
            Arc::new(GoCell::new(Some(k_closure_clone.clone()))),
            Arc::new(GoCell::new(Some({ let k_closure_clone_closure_clone = k_closure_clone.clone(); Arc::new(move || {
        throw(Arc::new(GoCell::new(Some(k_closure_clone_closure_clone.clone()))));
    }) as Arc<dyn Fn() -> () + Send + Sync> })))
        );
        let k_closure_clone = k.clone(); r#try(
            Arc::new(GoCell::new(Some("null".to_string()))),
            Arc::new(GoCell::new(Some(k_closure_clone.clone()))),
            Arc::new(GoCell::new(Some({ let k_closure_clone_closure_clone = k_closure_clone.clone(); Arc::new(move || {
        null(
            Arc::new(GoCell::new(Some(pair { a: Default::default(), b: Default::default() }))),
            Arc::new(GoCell::new(Some(k_closure_clone_closure_clone.clone())))
        );
    }) as Arc<dyn Fn() -> () + Send + Sync> })))
        );
        let k_closure_clone = k.clone(); let n_closure_clone = n.clone(); r#try(
            Arc::new(GoCell::new(Some("divide".to_string()))),
            Arc::new(GoCell::new(Some(k_closure_clone.clone()))),
            Arc::new(GoCell::new(Some({ let k_closure_clone_closure_clone = k_closure_clone.clone(); Arc::new(move || {
        divide(
            Arc::new(GoCell::new(Some(k_closure_clone_closure_clone.clone()))),
            Arc::new(GoCell::new(Some(5))),
            Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*n_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y })))
        );
    }) as Arc<dyn Fn() -> () + Send + Sync> })))
        );
        let k_closure_clone = k.clone(); r#try(
            Arc::new(GoCell::new(Some("write".to_string()))),
            Arc::new(GoCell::new(Some(k_closure_clone.clone()))),
            Arc::new(GoCell::new(Some({ let k_closure_clone_closure_clone = k_closure_clone.clone(); Arc::new(move || {
        write(Arc::new(GoCell::new(None)), Arc::new(GoCell::new(None)), Arc::new(GoCell::new(Some(k_closure_clone_closure_clone.clone()))));
    }) as Arc<dyn Fn() -> () + Send + Sync> })))
        );
        let k_closure_clone = k.clone(); r#try(
            Arc::new(GoCell::new(Some("convert".to_string()))),
            Arc::new(GoCell::new(Some(k_closure_clone.clone()))),
            Arc::new(GoCell::new(Some({ let k_closure_clone_closure_clone = k_closure_clone.clone(); Arc::new(move || {
        convert(Arc::new(GoCell::new(Some(Box::new("s".to_string()) as Box<dyn Any + Send + Sync>))), Arc::new(GoCell::new(Some(k_closure_clone_closure_clone.clone()))));
    }) as Arc<dyn Fn() -> () + Send + Sync> })))
        );
        let k_closure_clone = k.clone(); let n_closure_clone = n.clone(); r#try(
            Arc::new(GoCell::new(Some("slice".to_string()))),
            Arc::new(GoCell::new(Some(k_closure_clone.clone()))),
            Arc::new(GoCell::new(Some({ let k_closure_clone_closure_clone = k_closure_clone.clone(); Arc::new(move || {
        slice(
            Arc::new(GoCell::new(None)),
            Arc::new(GoCell::new(Some(k_closure_clone_closure_clone.clone()))),
            Arc::new(GoCell::new(Some({ let __tmp_x = 5; let __tmp_y = { let __v = (*n_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y })))
        );
    }) as Arc<dyn Fn() -> () + Send + Sync> })))
        );
        call(Arc::new(GoCell::new(Some(k.clone()))));
    }
}