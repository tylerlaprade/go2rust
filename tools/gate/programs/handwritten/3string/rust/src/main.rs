fn greet(name: &str) -> String {
    "Hello, ".to_string() + name + "!"
}

fn main() {
    println!("{}", greet("René"));
}
