use go::func::Func;
use go::ptr::Ptr;
use std::sync::Arc;

type Fib = Func<dyn Fn(isize) -> isize + Send + Sync>;

pub fn once(i: isize) -> isize {
    let fib = Ptr::new(Fib::default());
    {
        let captured = fib.clone();
        fib.set(Func::of(Arc::new(move |n| {
            if n < 2 {
                return n;
            }
            captured.get()(n - 1) + captured.get()(n - 2)
        })));
    }
    fib.get()(i % 5 + 2)
}
