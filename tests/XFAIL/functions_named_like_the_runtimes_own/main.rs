#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
include!("__go2rust_helpers.rs");
use go2rust_stdlib_stubs::*;
mod func;
mod panic;
use func::*;
use panic::*;

use std::fmt::{Display, Formatter};

#[allow(unused_macros)]
macro_rules! print {
    ($($__arg:tt)*) => {{
        std::print!($($__arg)*);
        std::io::Write::flush(&mut std::io::stdout()).ok();
    }};
}
#[derive(Debug, Clone)]
pub struct thing {
    pub n: Arc<GoCell<Option<i64>>>,
}

impl thing {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.n.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            n: __go_clone_0_0,
        }
    }
}


impl Default for thing {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            n: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for thing {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.n.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


impl thing {
    pub fn method(&self) {
        show(Arc::new(GoCell::new(Some("method value".to_string()))));
    }
}

pub fn show(name: Arc<GoCell<Option<String>>>) {
    println!("{} {}", format!("{}", "==".to_string()), format!("{}", { let __v = (*name.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    let mut pcs = Arc::new(GoCell::new(Some(vec![0usize; (40) as usize])));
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
        if { let __tmp_x = { let __selector_holder = (*f.lock().unwrap().as_ref().unwrap()).function.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; let __tmp_y = "".to_string(); __tmp_x != __tmp_y } && { let __tmp_x = { let __selector_holder = (*f.lock().unwrap().as_ref().unwrap()).function.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; let __tmp_y = "runtime.goexit".to_string(); __tmp_x != __tmp_y } && { let __tmp_x = { let __selector_holder = (*f.lock().unwrap().as_ref().unwrap()).function.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; let __tmp_y = "runtime.main".to_string(); __tmp_x != __tmp_y } {
        print!("  {} {}:{}\n", format!("{}", (*{ let __field = (*f.lock().unwrap().as_ref().unwrap()).function.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", (*path_filepath::base(Arc::new(GoCell::new(Some({ let __selector_holder = (*f.lock().unwrap().as_ref().unwrap()).file.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))).lock().unwrap().as_ref().unwrap())), format!("{}", (*{ let __field = (*f.lock().unwrap().as_ref().unwrap()).line.clone(); __field }.lock().unwrap().as_ref().unwrap())));
    }
        if !more {
        return;
    }
    }
}

pub fn boom() {
    std::panic::panic_any(Box::new("boom".to_string()) as Box<dyn Any + Send + Sync>);
}

fn main() {
    go_install_panic_exit();
    ::internal_bytealg::__go_init_all();
    ::internal_filepathlite::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::io::__go_init_all();
    ::math_bits::__go_init_all();
    ::path_filepath::__go_init_all();
    ::strings::__go_init_all();
    ::unicode::__go_init_all();
    ::unicode_utf8::__go_init_all();

    through_method__int(Arc::new(GoCell::new(Some(Arc::new(move || -> i64 {
        show(Arc::new(GoCell::new(Some("generic".to_string()))));
        1
    }) as Arc<dyn Fn() -> i64 + Send + Sync>))));
    plainly(Arc::new(GoCell::new(Some(Arc::new(move || {
        show(Arc::new(GoCell::new(Some("plain".to_string()))));
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
    {
        let __recv = runner { name: Arc::new(GoCell::new(Some("r".to_string()))), ..Default::default() };
        let __result = __recv.through_method(
            Arc::new(GoCell::new(Some(Arc::new(move || {
        show(Arc::new(GoCell::new(Some("a method of that name".to_string()))));
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
        );
        __result
    };
    {
        let __recv = runner { name: Arc::new(GoCell::new(Some("r".to_string()))), ..Default::default() };
        let __result = __recv.through_method(
            Arc::new(GoCell::new(Some({ let mut __recv = thing { n: Arc::new(GoCell::new(Some(1))), ..Default::default() }; Arc::new(move || { let mut __recv = __recv.clone(); __recv.method() }) as Arc<dyn Fn() -> () + Send + Sync> }))),
        );
        __result
    };
    let mut bound = Arc::new(GoCell::new(Some({ let mut __recv = runner { name: Arc::new(GoCell::new(Some("r".to_string()))), ..Default::default() }; Arc::new(move |__arg0: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>| { let mut __recv = __recv.clone(); __recv.through_method(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) -> () + Send + Sync> })));
    {
        let __f: Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) -> () + Send + Sync> = bound.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            Arc::new(GoCell::new(Some(Arc::new(move || {
        show(Arc::new(GoCell::new(Some("bound".to_string()))));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        )
    };
    run_defers(Arc::new(GoCell::new(Some(Arc::new(move || {
        show(Arc::new(GoCell::new(Some("run_defers".to_string()))));
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
    run_defers_panicking__int(
        Arc::new(GoCell::new(Some(Arc::new(move || {
        show(Arc::new(GoCell::new(Some("run_defers_panicking".to_string()))));
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
        Arc::new(GoCell::new(Some(1)))
    );
    run_defers_exiting(Arc::new(GoCell::new(Some(Arc::new(move || {
        show(Arc::new(GoCell::new(Some("run_defers_exiting".to_string()))));
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
    run_defers_at_return(Arc::new(GoCell::new(Some(Arc::new(move || {
        show(Arc::new(GoCell::new(Some("run_defers_at_return".to_string()))));
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
    run_defers_other(Arc::new(GoCell::new(Some(Arc::new(move || {
        show(Arc::new(GoCell::new(Some("run_defers_other".to_string()))));
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
    recovers(
        Arc::new(GoCell::new(Some("generic".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        through_method__int(Arc::new(GoCell::new(Some(Arc::new(move || -> i64 {
        boom();
        1
    }) as Arc<dyn Fn() -> i64 + Send + Sync>))));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    recovers(
        Arc::new(GoCell::new(Some("defers".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        run_defers(Arc::new(GoCell::new(Some(Arc::new(move || {
        boom();
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
}

impl GoValueClone for thing {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
