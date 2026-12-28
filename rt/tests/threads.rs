use std::cell::RefCell;
use std::sync::mpsc::channel;
use std::sync::Barrier;
use std::thread;

type Numbers = Vec<Box<usize>>;

fn numbers(from: usize) -> Numbers {
    (from..from + 1000).map(Box::new).collect()
}

fn collect_and_reuse_what_was_freed() {
    gort::gc::collect();
    std::hint::black_box(numbers(usize::MAX / 2));
}

fn assert_kept(held: &Numbers, from: usize) {
    collect_and_reuse_what_was_freed();
    assert!(held.iter().enumerate().all(|(i, n)| **n == from + i));
}

#[test]
fn threads_allocate_at_once() {
    let threads: Vec<_> = (0..4).map(|t| thread::spawn(move || (0..200).map(|i| numbers(t + i).len()).sum::<usize>())).collect();
    assert_eq!(threads.into_iter().map(|t| t.join().unwrap()).sum::<usize>(), 800_000);
}

#[test]
fn a_collection_finds_what_only_a_thread_s_stack_holds() {
    let all_hold = Barrier::new(4);
    thread::scope(|s| {
        for t in 0..4 {
            let all_hold = &all_hold;
            s.spawn(move || {
                let held = numbers(t);
                all_hold.wait();
                assert_kept(&held, t);
                all_hold.wait();
            });
        }
    });
}

#[test]
fn a_collection_finds_what_a_starting_thread_is_given() {
    for t in 0..50 {
        let given = numbers(t);
        let starting = thread::spawn(move || assert_kept(&given, t));
        collect_and_reuse_what_was_freed();
        starting.join().unwrap();
    }
}

struct SentWhenDropped(Numbers, std::sync::mpsc::Sender<Numbers>);

impl Drop for SentWhenDropped {
    fn drop(&mut self) {
        collect_and_reuse_what_was_freed();
        self.1.send(std::mem::take(&mut self.0)).unwrap();
    }
}

thread_local! {
    static HELD: RefCell<Option<SentWhenDropped>> = const { RefCell::new(None) };
}

#[test]
fn a_thread_that_ends_keeps_its_thread_locals_until_it_drops_them() {
    let (send, receive) = channel();
    for t in 0..4 {
        let send = send.clone();
        thread::spawn(move || HELD.set(Some(SentWhenDropped(numbers(t), send)))).join().unwrap();
        assert_kept(&receive.recv().unwrap(), t);
    }
}

#[test]
fn a_thread_that_panics_drops_what_it_holds_and_gives_its_payload() {
    let (send, receive) = channel();
    let panicked = thread::spawn(move || {
        let _held = SentWhenDropped(numbers(7), send);
        std::panic::resume_unwind(Box::new(numbers(8)));
    });
    assert_kept(&receive.recv().unwrap(), 7);
    let payload = panicked.join().unwrap_err();
    assert_kept(payload.downcast_ref().unwrap(), 8);
}

#[test]
fn a_thread_starts_goroutines_and_recovers_from_panics() {
    use gort::prelude::*;
    let answers = thread::spawn(|| {
        let c = Chan::<isize>::new(0);
        for i in 0..20 {
            go_spawn(move || c.send(i));
        }
        let sum: isize = (0..20).map(|_| c.recv()).sum();
        let mut went_on = false;
        defer_scope(|defers| {
            defers.push("recovers", || {
                let frame = gort::panic::deferred_frame("recovers");
                assert!(!gort::panic::recover(frame).is_nil());
            });
            went_on = true;
            gort::panic::nil_deref();
        });
        (sum, went_on)
    });
    assert_eq!(answers.join().unwrap(), (190, true));
}
