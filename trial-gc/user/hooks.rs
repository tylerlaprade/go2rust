use go::func::Func;
use go::ptr::Ptr;
use go::{get, set};

#[derive(Clone, Default)]
struct widget {
    id: isize,
    onClick: Func<dyn Fn() + Send + Sync>,
    prev: Ptr<widget>,
    next: Ptr<widget>,
}

pub fn once(i: isize) -> isize {
    let (mut head, mut tail) = (Ptr::<widget>::default(), Ptr::<widget>::default());
    for j in 0..100 {
        let w = Ptr::new(widget { id: i + j, prev: tail.clone(), ..Default::default() });
        if tail.is_nil() {
            head = w.clone();
        } else {
            set!(tail.next = w.clone());
        }
        tail = w;
    }
    let (mut sum, mut w) = (0, head);
    while !w.is_nil() {
        if get!(w.onClick).is_nil() {
            sum += get!(w.id) - i;
        }
        w = get!(w.next);
    }
    sum
}
