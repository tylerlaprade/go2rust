use std::time::Instant;

macro_rules! programs {
    ($($(#[$when:meta])? $name:ident),*) => {
        $($(#[$when])? mod $name {
            include!(concat!("../../user/", stringify!($name), ".rs"));
            #[cfg(feature = "traces")]
            include!(concat!("../../traces/", stringify!($name), ".rs"));
        })*
        fn find(name: &str) -> fn(isize) -> isize {
            match name {
                $($(#[$when])? stringify!($name) => $name::once,)*
                _ => panic!("no program {name}"),
            }
        }
    };
}
programs!(lru, tree, conn, callback, fib, trees, list, kept, queue, evict, hooks);

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let once = find(&args[1]);
    let rounds: isize = args[2].parse().unwrap();
    if ["list", "kept", "queue", "evict"].contains(&args[1].as_str()) {
        println!("{}", once(rounds));
        return;
    }
    let mut total = once(0);
    let before = go::probe::live();
    let start = Instant::now();
    for i in 0..rounds {
        total += once(i);
    }
    let took = start.elapsed();
    if args.len() > 3 {
        println!("{total} left {:.1}", (go::probe::live() - before) as f64 / rounds as f64);
    } else {
        println!("{total} us {:.2}", took.as_secs_f64() * 1e6 / rounds as f64);
    }
}
