//! Coroutines for iter.Pull: the sequence runs on a thread of its own,
//! and control passes back and forth one value at a time, so at any
//! moment only one side runs, as with Go's coroutines.

use std::sync::{Arc, Condvar, Mutex};

#[derive(PartialEq, Clone, Copy)]
enum Turn {
    Caller,
    Coro,
}

struct Inner<T> {
    slot: Option<T>,
    turn: Turn,
    started: bool,
    done: bool,
    stop: bool,
    /// The sequence's panic, which the puller's next or stop raises
    /// again, as Go's iter.Pull does.
    panicked: Option<Box<dyn std::any::Any + Send>>,
}

struct State<T> {
    m: Mutex<Inner<T>>,
    cv: Condvar,
    body: Mutex<Option<Box<dyn FnOnce(Yield<T>) + Send>>>,
}

/// The puller's side.
pub struct Pull<T> {
    st: Arc<State<T>>,
}

impl<T> Clone for Pull<T> {
    fn clone(&self) -> Self {
        Pull { st: self.st.clone() }
    }
}

/// The sequence's side: hands one value over and waits to be resumed.
pub struct Yield<T> {
    st: Arc<State<T>>,
}

impl<T> Clone for Yield<T> {
    fn clone(&self) -> Self {
        Yield { st: self.st.clone() }
    }
}

impl<T: Send + 'static> Pull<T> {
    pub fn start(body: impl FnOnce(Yield<T>) + Send + 'static) -> Pull<T> {
        let st = Arc::new(State {
            m: Mutex::new(Inner { slot: None, turn: Turn::Caller, started: false, done: false, stop: false, panicked: None }),
            cv: Condvar::new(),
            body: Mutex::new(Some(Box::new(body))),
        });
        Pull { st }
    }

    fn wait_for<'a>(&'a self, g: std::sync::MutexGuard<'a, Inner<T>>, turn: Turn) -> std::sync::MutexGuard<'a, Inner<T>> {
        self.st.cv.wait_while(g, |i| i.turn != turn).unwrap_or_else(|e| e.into_inner())
    }

    fn launch(&self) {
        let body = self.st.body.lock().unwrap_or_else(|e| e.into_inner()).take();
        let st = self.st.clone();
        std::thread::Builder::new()
            .stack_size(64 << 20)
            .spawn(move || {
                let mut panicked = None;
                {
                    let g = st.m.lock().unwrap_or_else(|e| e.into_inner());
                    let g = st.cv.wait_while(g, |i| i.turn != Turn::Coro).unwrap_or_else(|e| e.into_inner());
                    let stop = g.stop;
                    drop(g);
                    if !stop {
                        if let Some(b) = body {
                            let y = Yield { st: st.clone() };
                            panicked = crate::panic::catch(move || b(y)).err();
                        }
                    }
                }
                let mut g = st.m.lock().unwrap_or_else(|e| e.into_inner());
                g.panicked = panicked;
                g.done = true;
                g.turn = Turn::Caller;
                st.cv.notify_all();
            })
            .expect("go2rust: cannot start a coroutine");
    }

    /// The next value, and whether there was one.
    pub fn next(&self) -> (Option<T>, bool) {
        let mut g = self.st.m.lock().unwrap_or_else(|e| e.into_inner());
        if g.done {
            return (None, false);
        }
        if !g.started {
            g.started = true;
            drop(g);
            self.launch();
            g = self.st.m.lock().unwrap_or_else(|e| e.into_inner());
        }
        g.turn = Turn::Coro;
        self.st.cv.notify_all();
        let mut g = self.wait_for(g, Turn::Caller);
        if let Some(p) = g.panicked.take() {
            drop(g);
            std::panic::resume_unwind(p);
        }
        match g.slot.take() {
            Some(v) => (Some(v), true),
            None => (None, false),
        }
    }

    /// Ends the sequence: its yield returns false, and it runs to its end.
    pub fn stop(&self) {
        let mut g = self.st.m.lock().unwrap_or_else(|e| e.into_inner());
        if g.done {
            return;
        }
        if !g.started {
            g.done = true;
            return;
        }
        g.stop = true;
        g.turn = Turn::Coro;
        self.st.cv.notify_all();
        let mut g = self.st.cv.wait_while(g, |i| !i.done).unwrap_or_else(|e| e.into_inner());
        if let Some(p) = g.panicked.take() {
            drop(g);
            std::panic::resume_unwind(p);
        }
    }
}

impl<T> Yield<T> {
    /// Hands a value to the puller; false when the puller stopped.
    pub fn call(&self, v: T) -> bool {
        let mut g = self.st.m.lock().unwrap_or_else(|e| e.into_inner());
        if g.stop {
            return false;
        }
        g.slot = Some(v);
        g.turn = Turn::Caller;
        self.st.cv.notify_all();
        let g = self.st.cv.wait_while(g, |i| i.turn != Turn::Coro).unwrap_or_else(|e| e.into_inner());
        !g.stop
    }
}
