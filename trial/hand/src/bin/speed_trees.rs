use std::sync::Arc;

struct Node {
    left: Option<Arc<Node>>,
    right: Option<Arc<Node>>,
}

fn build(depth: isize) -> Arc<Node> {
    if depth == 0 {
        return Arc::new(Node { left: None, right: None });
    }
    Arc::new(Node { left: Some(build(depth - 1)), right: Some(build(depth - 1)) })
}

impl Node {
    fn count(&self) -> isize {
        let (Some(left), Some(right)) = (&self.left, &self.right) else { return 1 };
        1 + left.count() + right.count()
    }
}

fn main() {
    let n: isize = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut total = 0;
    let long = build(16);
    for _ in 0..n {
        total += build(12).count();
    }
    total += long.count();
    println!("{total}");
}
