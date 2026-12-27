use crate::go::GoUnder;
use crate::slice::Slice;

struct Words(*mut usize);

impl Words {
    fn of<W: GoUnder<Under = usize>>(s: &Slice<W>, expected: usize) -> Words {
        const { assert!(size_of::<W>() == size_of::<usize>() && align_of::<W>() == align_of::<usize>()) };
        assert!(s.len() as usize >= expected);
        Words(s.as_mut_slice().as_mut_ptr().cast())
    }

    unsafe fn get(&self, i: usize) -> usize {
        unsafe { self.0.add(i).read() }
    }

    unsafe fn set(&self, i: usize, word: usize) {
        unsafe { self.0.add(i).write(word) }
    }
}

pub fn addVV<W: GoUnder<Under = usize>>(z: Slice<W>, x: Slice<W>, y: Slice<W>) -> W {
    let n = z.len() as usize;
    let (z, x, y) = (Words::of(&z, n), Words::of(&x, n), Words::of(&y, n));
    let mut carry = false;
    for i in 0..n {
        unsafe {
            let (sum, first) = x.get(i).overflowing_add(y.get(i));
            let (sum, second) = sum.overflowing_add(carry as usize);
            z.set(i, sum);
            carry = first | second;
        }
    }
    W::wrap(carry as usize)
}

pub fn subVV<W: GoUnder<Under = usize>>(z: Slice<W>, x: Slice<W>, y: Slice<W>) -> W {
    let n = z.len() as usize;
    let (z, x, y) = (Words::of(&z, n), Words::of(&x, n), Words::of(&y, n));
    let mut borrow = false;
    for i in 0..n {
        unsafe {
            let (difference, first) = x.get(i).overflowing_sub(y.get(i));
            let (difference, second) = difference.overflowing_sub(borrow as usize);
            z.set(i, difference);
            borrow = first | second;
        }
    }
    W::wrap(borrow as usize)
}

pub fn lshVU<W: GoUnder<Under = usize>>(z: Slice<W>, x: Slice<W>, s: usize) -> W {
    let n = z.len() as usize;
    let (z, x) = (Words::of(&z, n), Words::of(&x, n));
    if n == 0 {
        return W::wrap(0);
    }
    if s == 0 {
        unsafe { std::ptr::copy(x.0, z.0, n) };
        return W::wrap(0);
    }
    let from_below = |word: usize| word >> (usize::BITS as usize - s);
    unsafe {
        let carry = from_below(x.get(n - 1));
        for i in (1..n).rev() {
            z.set(i, x.get(i) << s | from_below(x.get(i - 1)));
        }
        z.set(0, x.get(0) << s);
        W::wrap(carry)
    }
}

pub fn rshVU<W: GoUnder<Under = usize>>(z: Slice<W>, x: Slice<W>, s: usize) -> W {
    let n = z.len() as usize;
    let (z, x) = (Words::of(&z, n), Words::of(&x, n));
    if n == 0 {
        return W::wrap(0);
    }
    if s == 0 {
        unsafe { std::ptr::copy(x.0, z.0, n) };
        return W::wrap(0);
    }
    let from_above = |word: usize| word << (usize::BITS as usize - s);
    unsafe {
        let carry = from_above(x.get(0));
        for i in 1..n {
            z.set(i - 1, x.get(i - 1) >> s | from_above(x.get(i)));
        }
        z.set(n - 1, x.get(n - 1) >> s);
        W::wrap(carry)
    }
}

pub fn mulAddVWW<W: GoUnder<Under = usize>>(z: Slice<W>, x: Slice<W>, m: W, a: W) -> W {
    let n = z.len() as usize;
    let (z, x, m) = (Words::of(&z, n), Words::of(&x, n), m.under());
    let mut carry = a.under();
    for i in 0..n {
        unsafe {
            let (low, high) = x.get(i).carrying_mul(m, carry);
            z.set(i, low);
            carry = high;
        }
    }
    W::wrap(carry)
}

pub fn addMulVVWW<W: GoUnder<Under = usize>>(z: Slice<W>, x: Slice<W>, y: Slice<W>, m: W, a: W) -> W {
    let n = z.len() as usize;
    let (z, x, y, m) = (Words::of(&z, n), Words::of(&x, n), Words::of(&y, n), m.under());
    let mut carry = a.under();
    for i in 0..n {
        unsafe {
            let (low, high) = y.get(i).carrying_mul_add(m, x.get(i), carry);
            z.set(i, low);
            carry = high;
        }
    }
    W::wrap(carry)
}
