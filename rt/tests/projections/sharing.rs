use super::mem::{Gc, Ptr, Zero};
use super::place::Place;
use super::slice::{Slice, copy};
use crate::{addr, get, set};
use std::sync::atomic::{AtomicI32, AtomicU32, Ordering::SeqCst};
use std::sync::{Condvar, Mutex};
use std::thread;

#[derive(Clone, Copy, PartialEq, Debug)]
struct Point {
    x: isize,
    y: isize,
}

impl Zero for Point {
    fn zero() -> Self {
        Point { x: 0, y: 0 }
    }
}

#[derive(Clone, Copy)]
struct Server {
    handler: Handler,
    ch: Chan,
    point: Point,
    other: Point,
    cells: [isize; 4],
    list: Slice<isize>,
    next: Ptr<Server>,
}

#[derive(Clone, Copy)]
struct Handler(Ptr<isize>);

impl Zero for Handler {
    fn zero() -> Self {
        Handler(Ptr::zero())
    }
}

impl Handler {
    fn serve(&self, s: Ptr<Server>) -> isize {
        set!(s.handler = Handler(Ptr::new(9)));
        self.0.load()
    }
}

struct Pipe {
    sent: Mutex<Option<isize>>,
    changed: Condvar,
}

#[derive(Clone, Copy)]
struct Chan(Option<Gc<Pipe>>);

impl Zero for Chan {
    fn zero() -> Self {
        Chan(None)
    }
}

impl Chan {
    fn new() -> Chan {
        Chan(Some(Gc::new(Pipe {
            sent: Mutex::new(None),
            changed: Condvar::new(),
        })))
    }

    fn send(&self, v: isize) {
        let pipe = self.0.unwrap();
        let mut sent = pipe.sent.lock().unwrap();
        *sent = Some(v);
        pipe.changed.notify_all();
        while sent.is_some() {
            sent = pipe.changed.wait(sent).unwrap();
        }
    }

    fn recv(&self) -> isize {
        let pipe = self.0.unwrap();
        let mut sent = pipe.sent.lock().unwrap();
        while sent.is_none() {
            sent = pipe.changed.wait(sent).unwrap();
        }
        let v = sent.take().unwrap();
        pipe.changed.notify_all();
        v
    }
}

fn server() -> Ptr<Server> {
    Ptr::new(Server {
        handler: Handler(Ptr::new(1)),
        ch: Chan::new(),
        point: Point { x: 1, y: 2 },
        other: Point { x: 3, y: 4 },
        cells: [1, 2, 3, 4],
        list: Slice::from_vec(vec![1, 2, 3, 4]),
        next: Ptr::zero(),
    })
}

fn at_once(one: impl Fn() + Send, two: impl Fn() + Send) {
    thread::scope(|scope| {
        scope.spawn(move || (0..8).for_each(|_| one()));
        scope.spawn(move || (0..8).for_each(|_| two()));
    });
}

#[test]
fn mutex_state_stays_atomic_while_its_semaphore_is_addressed() {
    #[repr(C)]
    struct Words {
        state: i32,
        sema: u32,
    }
    let mut words = Words { state: 0, sema: 0 };
    let m = Ptr::from_raw(std::ptr::from_mut(&mut words));
    let state_ptr = addr!(m.state);
    let sema_ptr = addr!(m.sema);
    let state = unsafe { AtomicI32::from_ptr(state_ptr.raw()) };
    let sema = unsafe { AtomicU32::from_ptr(sema_ptr.raw()) };
    assert_eq!(state.fetch_add(1, SeqCst), 0);
    at_once(
        || {
            state.fetch_add(1, SeqCst);
        },
        || {
            let word = addr!(m.sema);
            unsafe { AtomicU32::from_ptr(word.raw()) }.fetch_add(1, SeqCst);
        },
    );
    assert_eq!(sema.load(SeqCst), 8);
    assert_eq!(state.load(SeqCst), 9);
}

#[test]
fn a_struct_field_is_copied_while_its_neighbor_is_replaced() {
    let s = server();
    at_once(
        || assert_eq!(get!(s.point), Point { x: 1, y: 2 }),
        || set!(s.other = Point { x: 5, y: 6 }),
    );
    assert_eq!(get!(s.other.y), 6);
}

#[test]
fn a_fields_address_is_used_while_its_neighbors_change() {
    let s = server();
    let x = addr!(s.point.x);
    at_once(
        || x.store(x.load() + 1),
        || {
            set!(s.point.y = get!(s.point.y) + 1);
            set!(s.cells[0] = 7);
        },
    );
    assert_eq!(get!(s.point), Point { x: 9, y: 10 });
}

#[test]
fn a_field_two_pointers_away_is_read_while_the_struct_between_changes() {
    let (s, next) = (server(), server());
    set!(s.next = next);
    at_once(
        || assert_eq!(get!((get!(s.next)).point.x), 1),
        || {
            set!(s.point.x = 2);
            set!(next.point.y = 3);
        },
    );
}

#[test]
fn slice_elements_change_beside_each_other() {
    let s = server();
    let list = get!(s.list);
    at_once(
        || {
            list.set(0, list.get(0) + 1);
            list.index_addr(1).store(0);
        },
        || {
            assert_eq!(list.get(2), 3);
            list.set(3, list.get(3) + 1);
        },
    );
    assert_eq!(list.to_vec(), [9, 0, 3, 12]);
}

#[test]
fn halves_of_an_array_are_sliced_copied_and_read_apart() {
    let s = server();
    let cells = addr!(s.cells);
    let (low, high) = (
        cells.slice(None, Some(2), None),
        cells.slice(Some(2), None, None),
    );
    let from = Slice::from_vec(vec![5isize, 6]);
    at_once(
        || assert_eq!(copy(&low, &from), 2),
        || assert_eq!(high.as_slice().iter().sum::<isize>(), 7),
    );
    assert_eq!(get!(s.cells), [5, 6, 3, 4]);
}

#[test]
fn an_append_within_capacity_leaves_the_elements_before_it_alone() {
    let whole = Slice::from_vec(vec![1isize, 2, 0, 0]);
    let two = whole.slice(None, Some(2), None);
    at_once(
        || assert_eq!(two.get(0) + two.get(1), 3),
        || assert_eq!(two.append(&[8, 9]).len(), 4),
    );
    assert_eq!(whole.to_vec(), [1, 2, 8, 9]);
}

#[test]
fn overlapping_copies_preserve_unaligned_pointers_and_padding() {
    #[derive(Clone, Copy)]
    #[repr(C)]
    struct Item {
        tag: u8,
        pointer: Ptr<i32>,
    }
    let mut storage = [std::mem::MaybeUninit::<Item>::uninit(); 4];
    let base = storage
        .as_mut_ptr()
        .cast::<u8>()
        .wrapping_add(1)
        .cast::<Item>();
    let items = Slice::from_raw(base, 3, 3);
    let mut values = [10, 20, 30];
    for (i, value) in values.iter_mut().enumerate() {
        items.set(
            i as isize,
            Item {
                tag: i as u8,
                pointer: Ptr::from_raw(value),
            },
        );
    }
    let tail = items.slice(Some(1), None, None);
    assert_eq!(copy(&tail, &items), 2);
    assert_eq!(items.get(2).pointer.load(), 20);
    assert_eq!(copy(&items, &tail), 2);
    assert_eq!(copy(&items, &items), 3);
    assert_eq!(items.get(1).tag, 1);
    items.get(1).pointer.store(42);
    assert_eq!(items.get(2).pointer.load(), 42);
    assert_eq!(copy(&items, &Slice::zero()), 0);
    assert_eq!(copy(&Slice::zero(), &items), 0);
}

#[test]
fn concurrent_copies_touch_only_the_shorter_length() {
    let mut data = [1, 2, 3, 4, 5, 6];
    let all = Slice::from_raw(data.as_mut_ptr(), 6, 6);
    let right = all.slice(Some(2), Some(4), None);
    let tail = all.slice(Some(4), None, None);
    at_once(
        || assert_eq!(copy(&all, &right), 2),
        || assert_eq!(copy(&tail, &all.slice(Some(2), None, None)), 2),
    );
    assert_eq!(data, [3, 4, 3, 4, 3, 4]);
}

#[test]
fn a_slice_is_appended_to_itself() {
    let whole = Slice::from_vec(vec![1isize, 2, 3, 0, 0]);
    let three = whole.slice(None, Some(3), None);
    let tail = whole.slice(Some(1), Some(3), None);
    assert_eq!(three.append_slice(&tail).to_vec(), [1, 2, 3, 2, 3]);
    assert_eq!(copy(&whole.slice(Some(1), None, None), &whole), 4);
    assert_eq!(whole.to_vec(), [1, 1, 2, 3, 2]);
}

#[test]
fn a_channel_field_is_replaced_once_its_receive_is_done() {
    let s = server();
    let ch = get!(s.ch);
    thread::scope(|scope| {
        scope.spawn(|| assert_eq!(get!(s.ch).recv(), 5));
        ch.send(5);
        set!(s.ch = Chan(None));
    });
}

#[test]
fn a_method_replaces_the_field_it_was_called_on() {
    let s = server();
    assert_eq!(Handler::serve(&get!(s.handler), s), 1);
    assert_eq!(get!(s.handler).0.load(), 9);
}

#[test]
fn a_range_goes_on_over_what_its_body_replaces() {
    let s = server();
    let mut sum = 0;
    for x in get!(s.cells) {
        set!(s.cells = [9; 4]);
        sum += x;
    }
    let list = get!(s.list);
    for i in 0..list.len() {
        set!(s.list = Slice::zero());
        sum += list.get(i);
    }
    assert_eq!(sum, 20);
}
