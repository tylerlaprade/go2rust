use go::ptr::Ptr;
use go::slice::Slice;
use go::string::{Str, lit};
use go::{get, set};

#[derive(Clone, Default)]
struct Node {
    Name: Str,
    Parent: Ptr<Node>,
    Children: Slice<Ptr<Node>>,
}

impl Node {
    fn Add(n: &Ptr<Node>, name: Str) -> Ptr<Node> {
        let child = Ptr::new(Node { Name: name, Parent: n.clone(), ..Default::default() });
        set!(n.Children = get!(n.Children).append([child.clone()]));
        child
    }

    fn Path(n: &Ptr<Node>) -> Str {
        if get!(n.Parent).is_nil() {
            return get!(n.Name);
        }
        Node::Path(&get!(n.Parent)) + lit("/") + get!(n.Name)
    }
}

pub fn once(_: isize) -> isize {
    let root = Ptr::new(Node { Name: lit("root"), ..Default::default() });
    let mut total = 0;
    for _ in 0..9 {
        let dir = Node::Add(&root, lit("dir"));
        for _ in 0..10 {
            total += Node::Path(&Node::Add(&dir, lit("file"))).len();
        }
    }
    total
}
