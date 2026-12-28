use std::collections::HashMap;

fn main() {
    let mut seen: HashMap<&str, isize> = HashMap::new();
    for w in ["a", "b", "a"] {
        *seen.entry(w).or_default() += 1;
    }
    println!(
        "{} {} {} {}",
        seen.get("a").copied().unwrap_or_default(),
        seen.get("b").copied().unwrap_or_default(),
        seen.get("c").copied().unwrap_or_default(),
        seen.len()
    );
}
