use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex};

pub struct Chan<T>(Arc<(Mutex<VecDeque<T>>, Condvar, usize)>);

impl<T> Clone for Chan<T> {
    fn clone(&self) -> Chan<T> {
        Chan(self.0.clone())
    }
}

impl<T> Chan<T> {
    pub fn make(cap: usize) -> Chan<T> {
        Chan(Arc::new((Mutex::new(VecDeque::new()), Condvar::new(), cap)))
    }

    pub fn send(&self, value: T) {
        let (items, room, cap) = &*self.0;
        let mut items = room.wait_while(items.lock().unwrap(), |items| items.len() >= *cap).unwrap();
        items.push_back(value);
    }

    pub fn try_recv(&self) -> Option<T> {
        let (items, room, _) = &*self.0;
        let value = items.lock().unwrap().pop_front();
        room.notify_one();
        value
    }
}
