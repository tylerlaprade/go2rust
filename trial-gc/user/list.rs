use go::ptr::Ptr;
use go::get;

#[derive(Clone, Default)]
struct item {
    value: isize,
    next: Ptr<item>,
}

pub fn once(n: isize) -> isize {
    let mut head = Ptr::<item>::default();
    for value in 0..n {
        head = Ptr::new(item { value, next: head });
    }
    get!(head.value) + 1
}
