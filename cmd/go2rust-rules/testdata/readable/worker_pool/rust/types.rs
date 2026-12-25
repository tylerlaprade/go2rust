// Translated from Go by go2rust.

use super::*;
use gort::prelude::*;

go_metadata! {
    struct Job("main.Job", "main", 16, comparable) {
        exported ID: isize,
        exported Input: isize,
    }
}

go_metadata! {
    struct Result("main.Result", "main", 40, comparable) {
        exported Job: Job,
        exported Output: isize,
        exported Err: error,
    }
}

go_metadata! {
    struct Stats("main.Stats", "main", 24, comparable) {
        private mu: sync::Mutex,
        private finished: isize,
        private failed: isize,
    }
    pointer record(a0_: error) -> () = "main.record(error)";
}
