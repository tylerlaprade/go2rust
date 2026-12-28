use go::ptr::Ptr;
use go::slice::Slice;
use go::{get, set};

#[derive(Clone, Default)]
struct conn {
    buffer: Slice<u8>,
    current: Ptr<request>,
}

#[derive(Clone, Default)]
struct request {
    conn: Ptr<conn>,
    path: isize,
}

pub fn once(i: isize) -> isize {
    let c = Ptr::new(conn { buffer: Slice::make(4096), ..Default::default() });
    let r = Ptr::new(request { conn: c.clone(), path: i });
    set!(c.current = r);
    let r = get!(c.current);
    let back = get!(r.conn);
    get!(back.buffer).set(i & 4095, 1);
    get!(c.buffer).get(i & 4095) as isize + (get!(r.path) - i)
}
