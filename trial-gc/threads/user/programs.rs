use go::map::Map;
use go::ptr::Ptr;
use go::{get, set};

#[derive(Clone, Default)]
struct node {
    id: isize,
    check: isize,
    next: Ptr<node>,
    parent: Ptr<node>,
    left: Ptr<node>,
    right: Ptr<node>,
}

fn NewNode(id: isize) -> Ptr<node> {
    Ptr::new(node { id, check: id * 7 + 3, ..Default::default() })
}

fn intact(n: &Ptr<node>) -> isize {
    let (id, check) = (get!(n.id), get!(n.check));
    if check != id * 7 + 3 {
        println!("WRONG id {id} check {check}");
        std::process::exit(3);
    }
    id
}

fn garbage(n: isize) {
    for i in 0..n {
        let g = NewNode(-1 - i);
        set!(g.check = -i);
        std::hint::black_box(g);
    }
}

fn list(from: isize, n: isize) -> Ptr<node> {
    let mut first = Ptr::default();
    for i in 0..n {
        let j = NewNode(from + i);
        set!(j.next = first);
        first = j;
    }
    first
}

fn sum(first: Ptr<node>) -> isize {
    let mut total = 0;
    let mut n = first;
    while !n.is_nil() {
        total += intact(&n);
        n = get!(n.next);
    }
    total
}

pub fn pipeline(rounds: isize) -> isize {
    let work: Chan<Ptr<node>> = Chan::make(4);
    let done: Chan<Ptr<node>> = Chan::make(4);
    go(move || {
        for i in 0..rounds {
            work.send(list(i, 50));
        }
        work.close();
    });
    for _ in 0..3 {
        go(move || {
            while let Some(first) = work.recv() {
                let mut turned = Ptr::default();
                let mut n = first;
                while !n.is_nil() {
                    let c = NewNode(intact(&n) + 1);
                    set!(c.next = turned);
                    turned = c;
                    n = get!(n.next);
                }
                done.send(turned);
            }
        });
    }
    let mut total = 0;
    for _ in 0..rounds {
        total += sum(done.recv().unwrap());
    }
    total - rounds * (rounds - 1) / 2 * 50 - rounds * (50 * 49 / 2 + 50)
}

pub fn cache(rounds: isize) -> isize {
    let lock: Chan<isize> = Chan::make(1);
    let done: Chan<isize> = Chan::make(4);
    let items: Map<isize, Ptr<node>> = Map::make();
    for who in 0..4 {
        let items = items.clone();
        go(move || {
            let mut wrong = 0;
            for i in 0..rounds {
                let key = (i * 31 + who * 17) % 200;
                lock.send(1);
                let (n, ok) = items.lookup(&key);
                lock.recv();
                if ok && intact(&n) != key {
                    wrong += 1;
                }
                let new = NewNode(key);
                lock.send(1);
                items.set(key, new);
                if i % 3 == 0 {
                    items.delete(&((key + 100) % 200));
                }
                lock.recv();
            }
            done.send(wrong);
        });
    }
    (0..4).map(|_| done.recv().unwrap()).sum()
}

fn build(parent: Ptr<node>, id: isize, depth: isize, apart: isize) -> Ptr<node> {
    let n = NewNode(id);
    set!(n.parent = parent);
    if depth == 0 {
        return n;
    }
    if apart > 0 {
        let c: Chan<Ptr<node>> = Chan::make(1);
        let up = n.clone();
        go(move || c.send(build(up, id * 2, depth - 1, apart - 1)));
        set!(n.right = build(n.clone(), id * 2 + 1, depth - 1, apart - 1));
        set!(n.left = c.recv().unwrap());
    } else {
        set!(n.left = build(n.clone(), id * 2, depth - 1, 0));
        set!(n.right = build(n.clone(), id * 2 + 1, depth - 1, 0));
    }
    n
}

fn count(n: Ptr<node>) -> isize {
    if n.is_nil() {
        return 0;
    }
    let id = intact(&n);
    let p = get!(n.parent);
    if !p.is_nil() && intact(&p) != id / 2 {
        println!("WRONG parent of {id}");
        std::process::exit(3);
    }
    1 + count(get!(n.left)) + count(get!(n.right))
}

pub fn trees(rounds: isize) -> isize {
    let mut wrong = 0;
    for _ in 0..rounds {
        wrong += (count(build(Ptr::default(), 1, 10, 2)) != 2047) as isize;
    }
    wrong
}

pub fn short(rounds: isize) -> isize {
    thread_local!(static HELD: std::cell::RefCell<Option<Ptr<node>>> = const { std::cell::RefCell::new(None) });
    let done: Chan<isize> = Chan::make(4);
    for i in 0..rounds {
        for j in 0..4 {
            let n = NewNode(i * 4 + j);
            go(move || {
                intact(&n);
                let id = i * 4 + j;
                HELD.with(|h| *h.borrow_mut() = Some(list(id, 20)));
                std::hint::black_box(n);
                garbage(300);
                let held = HELD.with(|h| h.borrow_mut().take());
                done.send(sum(held.unwrap()) - id * 20 - 190);
            });
        }
        garbage(300);
        if i % 20 == 0 {
            go::probe::live();
        }
        for _ in 0..4 {
            if done.recv().unwrap() != 0 {
                return 1;
            }
        }
    }
    0
}

pub fn run() {
    let args: Vec<String> = std::env::args().collect();
    let rounds: isize = args[2].parse().unwrap();
    let once = match args[1].as_str() {
        "pipeline" => pipeline,
        "cache" => cache,
        "trees" => trees,
        "short" => short,
        name => panic!("no program {name}"),
    };
    let first = once(rounds / 10 + 1);
    let before = go::probe::live();
    let start = std::time::Instant::now();
    let wrong = once(rounds);
    let took = start.elapsed();
    println!("{} wrong {} ms {:.0} left {} bytes a round", args[1], first + wrong, took.as_secs_f64() * 1e3, (go::probe::live() - before) / rounds);
}
