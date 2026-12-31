# `go_input`

**Please remove this and add checks.**

Your program was translated from Go, and it reads typed input here exactly as
the Go did, oddities included. That keeps the first day of the Rust version
safe. It isn't how you'd want to read input in Rust. When the program works,
take these calls out and write the checks you want.

`scan_like_go` is Go's `fmt.Scan`, and `scan_line_like_go` is `fmt.Scanln`:

```rust,no_run
let mut bet = 0_usize;
if let Err(err) = go_input::scan_like_go(&mut [&mut bet]) {
    println!("Invalid bet: {err}");
}
```

## What it does that `read_line` doesn't

`read_line` hands you a whole line, and you decide what's valid. These
functions decide the way Go does. When Go reads a whole number:

| Typed | What the program gets |
|---|---|
| `010` | 8, because a leading zero means base 8 |
| `0x10` | 16 |
| `1.5` | 1, and the next call reads 5 |
| `08` | 0, and the 8 is lost |
| `$10` | An error, and the next call reads 10 |
| `10 20` | 10, and the next call reads 20 |

`scan_like_go` also waits through blank lines. `scan_line_like_go` stops at the
end of the line. After an error, the values read before it stay filled,
`err.count()` says how many there are, and printing `err` gives Go's words.
`err.is_eof()` is Go's `err == io.EOF`.

## What to write in its place

```rust,no_run
use std::io::{self, Write};

fn read_bet(balance: usize) -> io::Result<Option<usize>> {
    let mut line = String::new();
    loop {
        print!("Enter your bet: ");
        io::stdout().flush()?;
        line.clear();
        if io::stdin().read_line(&mut line)? == 0 {
            return Ok(None);
        }
        match line.trim().parse() {
            Ok(bet) if bet <= balance => return Ok(Some(bet)),
            Ok(_) => println!("You only have ${balance}."),
            Err(_) => println!("Please enter a whole number."),
        }
    }
}
```

This is a change people can notice: `010` is now 10, and `10 20` is refused.
`None` means the input ended.

Replace all the calls in a program together. `read_line` reads ahead, so a
`go_input` call after it can miss input.

## What it leaves out

Complex numbers, Go types with a `Scan` method of their own, and comparing an
error with `strconv.ErrRange` or `strconv.ErrSyntax`.

## How it's tested

The tests give the same input to a real Go program and to this crate, and
compare what each one reads and what it leaves unread. They run on macOS, and
on Linux and Windows with x86-64 processors, with input from files, pipes and a
terminal. On Windows the terminal is a real console, but the test sends the
keys; nobody typed them. Windows on ARM hasn't been run.

## License

MIT or Apache-2.0, as you choose, plus Go's BSD license for the parts that
follow Go's own source. Go's is in `LICENSE-GO`.
