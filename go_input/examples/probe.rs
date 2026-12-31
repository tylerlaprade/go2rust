use go_input::{Value, scan_like_go, scan_line_like_go};
use std::env;
use std::io::{self, Write};

fn main() {
    let calls: Vec<String> = env::args().skip(1).collect();
    if calls == ["slots"] {
        slots();
        return;
    }
    for call in &calls {
        let (times, call) = call.split_once('*').unwrap_or(("1", call));
        let (name, types) = call.split_once(':').expect("a call and its types");
        for _ in 0..times.parse().expect("a number of calls") {
            scan(name, types);
        }
    }
}

fn scan(name: &str, types: &str) {
    let mut variables: Vec<Box<dyn Variable>> = types
        .split(',')
        .filter(|name| !name.is_empty())
        .map(variable)
        .collect();
    let mut values: Vec<&mut dyn Value> = variables.iter_mut().map(|v| v.value()).collect();
    let result = match name {
        "scan" => scan_like_go(&mut values),
        "scanln" => scan_line_like_go(&mut values),
        _ => panic!("unknown call {name}"),
    };
    match result {
        Ok(count) => print!("{count} <nil> false"),
        Err(err) => print!("{} {err} {}", err.count(), err.is_eof()),
    }
    for variable in &variables {
        print!(" {}", variable.show());
    }
    println!();
}

trait Variable {
    fn value(&mut self) -> &mut dyn Value;
    fn show(&self) -> String;
}

macro_rules! variables {
    ($($variable:ty: $value:ident => $show:expr;)*) => {$(
        impl Variable for $variable {
            fn value(&mut self) -> &mut dyn Value {
                self
            }

            fn show(&self) -> String {
                let $value = self;
                $show
            }
        }
    )*};
}

variables! {
    i8: v => v.to_string();
    i16: v => v.to_string();
    i32: v => v.to_string();
    i64: v => v.to_string();
    isize: v => v.to_string();
    u8: v => v.to_string();
    u16: v => v.to_string();
    u32: v => v.to_string();
    u64: v => v.to_string();
    usize: v => v.to_string();
    f32: v => if v.is_nan() { "NaN".to_string() } else { format!("{:08x}", v.to_bits()) };
    f64: v => if v.is_nan() { "NaN".to_string() } else { format!("{:016x}", v.to_bits()) };
    bool: v => v.to_string();
    String: v => format!("[{v}]");
    Vec<u8>: v => format!("[{}]", str::from_utf8(v).expect("Go replaces malformed bytes"));
}

fn variable(name: &str) -> Box<dyn Variable> {
    match name {
        "int8" => Box::new(7_i8),
        "int16" => Box::new(7_i16),
        "int32" => Box::new(7_i32),
        "int64" => Box::new(7_i64),
        "int" => Box::new(7_isize),
        "uint8" => Box::new(7_u8),
        "uint16" => Box::new(7_u16),
        "uint32" => Box::new(7_u32),
        "uint64" => Box::new(7_u64),
        "uint" => Box::new(7_usize),
        "float32" => Box::new(7_f32),
        "float64" => Box::new(7_f64),
        "bool" => Box::new(true),
        "string" => Box::new("7".to_string()),
        "bytes" => Box::new(b"7".to_vec()),
        _ => panic!("unknown type {name}"),
    }
}

fn slots() {
    let mut name = String::new();
    prompt("Enter your name: ");
    if let Err(err) = scan_line_like_go(&mut [&mut name]) {
        println!("Error reading input: {err}");
    } else {
        println!("Hello {name}, lets play!");
    }
    let balance = 200_usize;
    for _ in 0..20 {
        prompt(&format!(
            "Enter your bet (balance = ${balance}, enter 0 to quit): "
        ));
        let mut bet = 0;
        if scan_like_go(&mut [&mut bet]).is_err() {
            println!("Invalid bet. Please enter a whole non-negative number.");
            continue;
        }
        if bet > balance {
            println!("Insufficient balance. Try again.");
            continue;
        }
        println!("BET={bet}");
        if bet == 0 {
            return;
        }
    }
}

fn prompt(text: &str) {
    print!("{text}");
    io::stdout().flush().expect("standard output");
}
