fn half(n: isize) -> Result<isize, &'static str> {
    if n % 2 != 0 {
        return Err("odd number");
    }
    Ok(n / 2)
}

fn main() {
    for n in [8isize, 7] {
        match half(n) {
            Err(err) => println!("error: {err}"),
            Ok(h) => println!("{h}"),
        }
    }
}
