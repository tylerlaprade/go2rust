use std::collections::HashMap;

fn once(i: isize) -> isize {
    let mut counts: HashMap<String, isize> = HashMap::new();
    for j in 0..200 {
        let word = "ab".repeat((j % 7) as usize) + &((i + j) % 50).to_string();
        *counts.entry(word).or_default() += 1;
    }
    counts.len() as isize
}

fn main() {
    let n: isize = std::env::args().nth(1).unwrap().parse().unwrap();
    println!("{}", (0..n).map(once).sum::<isize>());
}
