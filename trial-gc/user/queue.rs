use go::ptr::Ptr;
use go::{get, set};

#[derive(Clone, Default)]
struct job {
    id: isize,
    next: Ptr<job>,
}

#[derive(Clone, Default)]
struct queue {
    first: Ptr<job>,
    last: Ptr<job>,
}

fn push(q: &Ptr<queue>, id: isize) {
    let j = Ptr::new(job { id, ..Default::default() });
    if get!(q.last).is_nil() {
        set!(q.first = j.clone());
    } else {
        let last = get!(q.last);
        set!(last.next = j.clone());
    }
    set!(q.last = j);
}

fn pop(q: &Ptr<queue>) -> isize {
    let j = get!(q.first);
    set!(q.first = get!(j.next));
    if get!(q.first).is_nil() {
        set!(q.last = Ptr::default());
    }
    get!(j.id)
}

pub fn once(rounds: isize) -> isize {
    let q = Ptr::new(queue::default());
    for i in 0..10 {
        push(&q, i);
    }
    let mut sum = 0;
    for i in 0..rounds {
        push(&q, i);
        sum += pop(&q) & 1;
    }
    sum
}
