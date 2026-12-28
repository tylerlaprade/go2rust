fn main() {
    let mut sum: isize = 0;
    let mut i: isize = 1;
    while i <= 10 {
        sum += i * i;
        i += 1;
    }
    println!("sum {sum}");
}
