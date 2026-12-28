use go::map::Map;
use go::ptr::Ptr;
use go::{get, set};

#[derive(Clone, Default)]
struct entry {
    key: isize,
    value: isize,
    prev: Ptr<entry>,
    next: Ptr<entry>,
}

#[derive(Clone, Default)]
struct LRU {
    size: isize,
    items: Map<isize, Ptr<entry>>,
    head: Ptr<entry>,
    tail: Ptr<entry>,
}

fn NewLRU(size: isize) -> Ptr<LRU> {
    let c = Ptr::new(LRU { size, items: Map::make(), ..Default::default() });
    let head = Ptr::new(entry::default());
    let tail = Ptr::new(entry::default());
    set!(c.head = head.clone());
    set!(c.tail = tail.clone());
    set!(head.next = tail.clone());
    set!(tail.prev = head);
    c
}

impl LRU {
    fn unlink(e: &Ptr<entry>) {
        let prev = get!(e.prev);
        let next = get!(e.next);
        set!(prev.next = next.clone());
        set!(next.prev = prev);
    }

    fn toFront(c: &Ptr<LRU>, e: &Ptr<entry>) {
        let head = get!(c.head);
        let first = get!(head.next);
        set!(e.prev = head.clone());
        set!(e.next = first.clone());
        set!(first.prev = e.clone());
        set!(head.next = e.clone());
    }

    fn Get(c: &Ptr<LRU>, key: isize) -> (isize, bool) {
        let (e, ok) = get!(c.items).lookup(&key);
        if !ok {
            return (0, false);
        }
        LRU::unlink(&e);
        LRU::toFront(c, &e);
        (get!(e.value), true)
    }

    fn Put(c: &Ptr<LRU>, key: isize, value: isize) {
        let (e, ok) = get!(c.items).lookup(&key);
        if ok {
            set!(e.value = value);
            LRU::unlink(&e);
            LRU::toFront(c, &e);
            return;
        }
        if get!(c.items).len() == get!(c.size) {
            let tail = get!(c.tail);
            let last = get!(tail.prev);
            LRU::unlink(&last);
            get!(c.items).delete(&get!(last.key));
        }
        let e = Ptr::new(entry { key, value, ..Default::default() });
        get!(c.items).set(key, e.clone());
        LRU::toFront(c, &e);
    }
}

pub fn once(i: isize) -> isize {
    let c = NewLRU(100);
    for j in 0..150 {
        LRU::Put(&c, j, i);
    }
    let mut found = 0;
    for j in 0..150 {
        let (v, ok) = LRU::Get(&c, j);
        if ok && v == i {
            found += 1;
        }
    }
    found
}
