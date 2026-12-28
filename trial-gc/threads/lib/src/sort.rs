use super::slice::Slice;

impl<T: Clone + Default> Slice<T> {
    pub fn sort_func(&self, compare: &dyn Fn(T, T) -> isize) {
        let mut sorted: Vec<T> = self.into_iter().collect();
        sorted.sort_by(|a, b| compare(a.clone(), b.clone()).cmp(&0));
        for (i, value) in (0..).zip(sorted) {
            self.set(i, value);
        }
    }
}

pub fn compare<T: Ord>(a: T, b: T) -> isize {
    a.cmp(&b) as isize
}
