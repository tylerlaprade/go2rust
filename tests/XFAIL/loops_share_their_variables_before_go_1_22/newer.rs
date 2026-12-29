use crate::{
    GoCell,
    GoCellGuard,
    GoChannel,
    GoSlice,
    GoSliceAppendBoxed,
    GoSliceFromSlice,
    GoSliceHeader,
    Vec,
    WaitGroup,
    format_slice,
    format_slice_values,
    format_slice_wrapped,
    go_cell_check_none_held,
    go_hint_receiver,
    go_hint_receiver_mut,
    go_receiver_ptr,
    go_receiver_ptr_mut,
    go_recover,
    go_restore_panic_hook,
    go_resume_unrecovered_panic,
    go_runtime_error_text,
    go_set_receiver_handle,
    go_silence_panic_hook,
    go_store_panic_payload,
    go_take_panic_payload,
    go_take_receiver_handle,
};

use crate::{generic__int, show};

use std::sync::{Arc};

#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
pub fn newer() {
    let mut read: Arc<GoCell<Option<Vec<Arc<GoCell<Option<Arc<dyn Fn() -> i64 + Send + Sync>>>>>>>> = Arc::new(GoCell::new(None));
    let mut i = Arc::new(GoCell::new(Some(0i64)));
    while { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 3; __tmp_x < __tmp_y } {
        let i_closure_clone = Arc::new(GoCell::new((*i.lock().unwrap()).clone())); { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = read.clone(); let __append_value = Arc::new(GoCell::new(Some(Arc::new(move || -> i64 {
        return { let __v = (*i_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v };
    }) as Arc<dyn Fn() -> i64 + Send + Sync>))); let mut __appended: Vec<Arc<GoCell<Option<Arc<dyn Fn() -> i64 + Send + Sync>>>>> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *read.lock().unwrap() = __slice_header; };
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    for v in vec![4i64, 5i64].iter().copied() {
        let v_closure_clone = v.clone(); { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = read.clone(); let __append_value = Arc::new(GoCell::new(Some(Arc::new(move || -> i64 {
        v_closure_clone
    }) as Arc<dyn Fn() -> i64 + Send + Sync>))); let mut __appended: Vec<Arc<GoCell<Option<Arc<dyn Fn() -> i64 + Send + Sync>>>>> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *read.lock().unwrap() = __slice_header; };
    }
    for i in 0..((3) as i64) {
        let i_closure_clone = i.clone(); { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = read.clone(); let __append_value = Arc::new(GoCell::new(Some(Arc::new(move || -> i64 {
        i_closure_clone
    }) as Arc<dyn Fn() -> i64 + Send + Sync>))); let mut __appended: Vec<Arc<GoCell<Option<Arc<dyn Fn() -> i64 + Send + Sync>>>>> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *read.lock().unwrap() = __slice_header; };
    }
    show(Arc::new(GoCell::new(Some("a newer file".to_string()))), read.clone());
    let mut at = generic__int(Arc::new(GoCell::new(Some(vec![1i64, 2i64]))));
    let mut at = { let __slice_header = GoSliceHeader::go_slice_header(&at); Arc::new(GoCell::new(__slice_header)) };
    println!("{} {}", format!("{}", {
        let __left = { let __seq = { let __seq_holder = at.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() };
        let __right = { let __seq = { let __seq_holder = at.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() };
        let __both_nil = (*__left.lock().unwrap()).is_none() && (*__right.lock().unwrap()).is_none();
        let __eq = __both_nil || Arc::ptr_eq(&__left, &__right);
        __eq
    }), format!("{}", { let __v = (*{ let __seq = { let __seq_holder = at.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }.lock().unwrap().as_ref().unwrap()).clone(); __v }));
}