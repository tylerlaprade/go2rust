use go::get;
use go::ptr::Ptr;

#[derive(Clone, Default)]
struct node {
    left: Ptr<node>,
    right: Ptr<node>,
}

fn build(depth: isize) -> Ptr<node> {
    if depth == 0 {
        return Ptr::new(node::default());
    }
    Ptr::new(node { left: build(depth - 1), right: build(depth - 1) })
}

fn count(n: &Ptr<node>) -> isize {
    if get!(n.left).is_nil() {
        return 1;
    }
    1 + count(&get!(n.left)) + count(&get!(n.right))
}

pub fn once(i: isize) -> isize {
    if i < 0 {
        return count(&build(16));
    }
    count(&build(12))
}
