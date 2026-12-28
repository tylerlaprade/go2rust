use std::cell::RefCell;
use std::rc::{Rc, Weak};

struct Node {
    _name: &'static str,
    parent: Weak<Node>,
    children: RefCell<Vec<Rc<Node>>>,
}

impl Node {
    fn add(self: &Rc<Self>, name: &'static str) -> Rc<Node> {
        let c = Rc::new(Node { _name: name, parent: Rc::downgrade(self), children: RefCell::default() });
        self.children.borrow_mut().push(c.clone());
        c
    }

    fn depth(&self) -> isize {
        self.parent.upgrade().map_or(0, |p| 1 + p.depth())
    }
}

fn once() -> isize {
    let root = Rc::new(Node { _name: "root", parent: Weak::new(), children: RefCell::default() });
    let mut depth = 0;
    for _ in 0..9 {
        let c = root.add("child");
        for _ in 0..10 {
            depth += c.add("leaf").depth();
        }
    }
    depth
}

fn main() {
    let n: isize = std::env::args().nth(1).unwrap().parse().unwrap();
    println!("{}", (0..n).map(|_| once()).sum::<isize>());
}
