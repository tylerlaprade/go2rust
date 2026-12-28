use go::map::Map;
use go::ptr::Ptr;
use go::slice::Slice;
use go::string::Str;
use go::{get, set};

#[derive(Clone, Default)]
struct record {
    id: isize,
    name: Str,
    peers: Slice<Ptr<record>>,
}

pub fn once(rounds: isize) -> isize {
    let all: Map<Str, Ptr<record>> = Map::make();
    let mut order = Slice::<Str>::default();
    for id in 0..5000 {
        let name = Str::from(format!("record {id}"));
        order = order.append([name.clone()]);
        all.set(name.clone(), Ptr::new(record { id, name, ..Default::default() }));
    }
    let mut wrong = 0;
    for i in 0..rounds {
        let a = all.get(&order.get(i * 7 % 5000));
        let b = all.get(&order.get(i * 13 % 5000));
        set!(a.peers = Slice::of([b.clone(), a.clone()]));
        set!(b.peers = Slice::of([a.clone(), b.clone()]));
        let fresh = Ptr::new(record { id: i % 5000, name: Str::from(format!("record {}", i % 5000)), ..Default::default() });
        all.set(get!(fresh.name), fresh);
        let c = all.get(&order.get(i * 31 % 5000));
        if get!(c.name) != Str::from(format!("record {}", get!(c.id))) {
            wrong += 1;
        }
        for p in &get!(c.peers) {
            if get!(p.name) != Str::from(format!("record {}", get!(p.id))) {
                wrong += 1;
            }
        }
    }
    all.len() + wrong
}
