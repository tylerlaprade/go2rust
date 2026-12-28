use gort::mem::Zero;

#[derive(Clone)]
struct Sent<T>(Option<T>);

impl<T> Zero for Sent<T> {
    fn zero() -> Sent<T> {
        Sent(None)
    }
}

struct Chan<T: 'static>(gort::chan::Chan<Sent<T>>);

impl<T> Clone for Chan<T> {
    fn clone(&self) -> Chan<T> {
        *self
    }
}

impl<T> Copy for Chan<T> {}

impl<T: Clone + Send + 'static> Chan<T> {
    fn make(cap: isize) -> Chan<T> {
        Chan(gort::chan::Chan::make(cap))
    }

    fn send(self, value: T) {
        self.0.send(Sent(Some(value)))
    }

    fn recv(self) -> Option<T> {
        self.0.recv2().0.0
    }

    fn close(self) {
        self.0.close()
    }
}

use gort::sched::spawn as go;

include!("../../user/programs.rs");

fn main() {
    gort::run_main(|| (), run)
}
