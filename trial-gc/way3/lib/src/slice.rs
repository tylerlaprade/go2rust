use std::fmt::{self, Display};
use std::ops::{Bound, RangeBounds};

use super::place::Place;
use super::ptr::Ptr;

pub struct Slice<T> {
    array: *const [Place<T>],
    start: usize,
    len: usize,
    cap: usize,
}

unsafe impl<T: Send> Send for Slice<T> {}
unsafe impl<T: Send> Sync for Slice<T> {}

impl<T> Clone for Slice<T> {
    fn clone(&self) -> Slice<T> {
        Slice {
            array: self.array,
            ..*self
        }
    }
}

impl<T> Default for Slice<T> {
    fn default() -> Slice<T> {
        Slice {
            array: std::ptr::slice_from_raw_parts(std::ptr::null(), 0),
            start: 0,
            len: 0,
            cap: 0,
        }
    }
}

impl<T: Clone + Default> Slice<T> {
    pub fn make(len: isize) -> Slice<T> {
        Slice::make_with(len, len)
    }

    pub fn make_with(len: isize, cap: isize) -> Slice<T> {
        assert!(0 <= len && len <= cap, "makeslice: len out of range");
        Slice::holding((0..len).map(|_| T::default()), cap as usize)
    }

    pub fn of(items: impl IntoIterator<Item = T>) -> Slice<T> {
        Slice::holding(items, 0)
    }

    fn holding(items: impl IntoIterator<Item = T>, cap: usize) -> Slice<T> {
        let mut array: Vec<Place<T>> = items.into_iter().map(Place::new).collect();
        let len = array.len();
        array.resize_with(cap.max(len), Place::default);
        Slice {
            start: 0,
            len,
            cap: array.len(),
            array: array.leak(),
        }
    }

    fn places(&self) -> &[Place<T>] {
        if self.is_nil() {
            return &[];
        }
        unsafe { &(&*self.array)[self.start..self.start + self.len] }
    }

    pub fn place(&self, i: isize) -> &Place<T> {
        self.places()
            .get(i as usize)
            .unwrap_or_else(|| panic!("index out of range [{i}] with length {}", self.len))
    }

    pub fn share(&self) -> Slice<T> {
        self.clone()
    }

    pub fn is_nil(&self) -> bool {
        self.array.is_null()
    }

    pub fn len(&self) -> isize {
        self.len as isize
    }

    pub fn cap(&self) -> isize {
        self.cap as isize
    }

    pub fn get(&self, i: isize) -> T {
        self.place(i).get()
    }

    pub fn set(&self, i: isize, value: T) {
        self.place(i).set(value)
    }

    pub fn at(&self, i: isize) -> Ptr<T>
    where
        T: Send + 'static,
    {
        let at = self.place(i).at();
        Ptr::into(at)
    }

    pub fn slice(&self, range: impl RangeBounds<isize>) -> Slice<T> {
        let lo = if let Bound::Included(&lo) = range.start_bound() { lo } else { 0 };
        let hi = if let Bound::Excluded(&hi) = range.end_bound() {
            hi
        } else {
            self.len()
        };
        assert!(
            0 <= lo && lo <= hi && hi <= self.cap(),
            "slice bounds out of range [{lo}:{hi}] with capacity {}",
            self.cap
        );
        Slice {
            array: self.array,
            start: self.start + lo as usize,
            len: (hi - lo) as usize,
            cap: self.cap - lo as usize,
        }
    }

    pub fn append(&self, items: impl IntoIterator<Item = T>) -> Slice<T> {
        let items: Vec<T> = items.into_iter().collect();
        let len = self.len + items.len();
        if items.is_empty() {
            return self.clone();
        }
        let grown = if len <= self.cap {
            self.clone()
        } else {
            Slice::holding(self, self.cap_to_hold(len))
        };
        let all = Slice { len, ..grown };
        for (place, item) in all.places()[self.len..].iter().zip(items) {
            place.set(item);
        }
        all
    }

    fn cap_to_hold(&self, len: usize) -> usize {
        let mut cap = self.cap;
        if len > 2 * cap {
            return len;
        }
        while cap < len {
            cap += if self.cap < 256 { cap } else { (cap + 3 * 256) / 4 };
        }
        cap
    }

    pub fn copy_from(&self, from: &Slice<T>) -> isize {
        let values: Vec<T> = from.into_iter().collect();
        self.places().iter().zip(values).map(|(place, value)| place.set(value)).count() as isize
    }

    pub fn equal(&self, other: &Slice<T>) -> bool
    where
        T: PartialEq,
    {
        self.into_iter().eq(other)
    }
}

impl<T: Clone + Default> From<Vec<T>> for Slice<T> {
    fn from(items: Vec<T>) -> Slice<T> {
        Slice::of(items)
    }
}

pub struct Iter<T>(Slice<T>, isize);

impl<T: Clone + Default> Iterator for Iter<T> {
    type Item = T;

    fn next(&mut self) -> Option<T> {
        self.1 += 1;
        (self.1 <= self.0.len()).then(|| self.0.get(self.1 - 1))
    }
}

impl<T: Clone + Default> IntoIterator for &Slice<T> {
    type Item = T;
    type IntoIter = Iter<T>;

    fn into_iter(self) -> Iter<T> {
        Iter(self.clone(), 0)
    }
}

impl<T: Clone + Default + Display> Display for Slice<T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let items: Vec<String> = self.into_iter().map(|v| v.to_string()).collect();
        write!(f, "[{}]", items.join(" "))
    }
}
