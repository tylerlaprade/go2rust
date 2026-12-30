package plain

const sliceType = `
#[derive(Clone)]
struct IntSlice {
    data: Rc<[Cell<isize>]>,
    start: usize,
    length: usize,
}

impl std::ops::Deref for IntSlice {
    type Target = [Cell<isize>];
    fn deref(&self) -> &Self::Target {
        &self.data[self.start..][..self.length]
    }
}

`

const sliceCapacity = `
impl IntSlice {
    fn capacity(&self) -> usize {
        self.data.len() - self.start
    }
}
`

const sliceMake = `
impl IntSlice {
    fn new(length: usize, room: Option<usize>) -> Self {
        let room = room.unwrap_or(length);
        assert!(length <= room);
        Self { data: vec![Cell::new(0); room].into(), start: 0, length }
    }
}
`

const sliceList = `
impl From<Vec<isize>> for IntSlice {
    fn from(values: Vec<isize>) -> Self {
        Self { length: values.len(), data: values.into_iter().map(Cell::new).collect(), start: 0 }
    }
}
`

const sliceView = `
impl IntSlice {
    fn view(&self, low: usize, high: usize) -> Self {
        assert!(low <= high && high <= self.capacity());
        Self { data: self.data.clone(), start: self.start + low, length: high - low }
    }
}
`

const slicePointer = `
#[derive(Clone)]
struct Element {
    data: Rc<[Cell<isize>]>,
    index: usize,
}

impl PartialEq for Element {
    fn eq(&self, other: &Self) -> bool {
        self.index == other.index && Rc::ptr_eq(&self.data, &other.data)
    }
}

impl std::ops::Deref for Element {
    type Target = Cell<isize>;
    fn deref(&self) -> &Self::Target {
        &self.data[self.index]
    }
}

impl IntSlice {
    fn pointer(&self, index: usize) -> Element {
        assert!(index < self.length);
        Element { data: self.data.clone(), index: self.start + index }
    }
}
`

const sliceAppend = `
impl IntSlice {
    fn append<const N: usize>(&mut self, values: [isize; N]) {
        let end = self.length.checked_add(N).unwrap();
        if end > self.capacity() {
            let room = grown_capacity(self.capacity(), end);
            let mut data = Vec::with_capacity(room);
            data.extend_from_slice(self);
            data.resize_with(room, Cell::default);
            self.data = data.into();
            self.start = 0;
        }
        for (cell, value) in self.data[self.start + self.length..].iter().zip(values) {
            cell.set(value);
        }
        self.length = end;
    }
}

fn grown_capacity(old: usize, end: usize) -> usize {
    let mut room = old * 2;
    if end > room {
        room = end;
    } else if old >= 256 {
        room = old;
        while room < end {
            room += (room + 768) / 4;
        }
    }
    const SIZES: &[usize] = &[
        1,2,3,4,6,8,10,12,14,16,18,20,22,24,26,28,30,32,36,40,44,48,52,56,60,64,
        72,80,88,96,112,128,144,160,176,192,224,256,288,336,384,400,432,512,608,
        672,768,816,848,864,1024,1184,1216,1280,1360,1536,1696,1792,2048,2304,2384,
        2560,2720,3072,3408,3584,4096,
    ];
    SIZES.iter().copied().find(|&n| n >= room).unwrap_or_else(|| room.next_multiple_of(1024))
}
`
