fn main() {
    let mut squares: Vec<isize> = Vec::new();
    let mut i: isize = 1;
    while i <= 5 {
        squares.push(i * i);
        i += 1;
    }
    let mut sum: isize = 0;
    for &s in &squares {
        sum += s;
    }
    println!("{} {sum}", squares.len());
}
