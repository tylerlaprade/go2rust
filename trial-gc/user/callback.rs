use go::func::Func;
use go::ptr::Ptr;
use go::{get, set};
use std::sync::Arc;

#[derive(Clone, Default)]
struct button {
    clicks: isize,
    onClick: Func<dyn Fn() + Send + Sync>,
}

pub fn once(_: isize) -> isize {
    let b = Ptr::new(button::default());
    let onClick: Func<dyn Fn() + Send + Sync> = {
        let b = b.clone();
        Func::of(Arc::new(move || set!(b.clicks = get!(b.clicks) + 1)))
    };
    set!(b.onClick = onClick);
    get!(b.onClick)();
    get!(b.clicks)
}
