mod common;

use common::PROGRAMS;
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};

const BETS: [&str; 37] = [
    "5",
    "  5  ",
    "",
    "bad",
    "-1",
    "1.5",
    "$10",
    "10 20",
    "1,000",
    "+5",
    "007",
    "0x5",
    "1_000",
    "18446744073709551616",
    "010",
    "08",
    "09",
    "018",
    "078",
    "0100",
    "0b101",
    "0o12",
    "0x_5",
    "1x2",
    "5x",
    "5 10",
    "1_0",
    "0_7",
    "_5",
    "0079",
    "0",
    "12__3",
    "201",
    "5\t10",
    "5\u{2003}10",
    "000",
    "0199",
];

const GAMES: [&[u8]; 13] = [
    b"Jo\n0\n",
    b"Jo Li\n0\n",
    b"\n0\n",
    b" Jo \n0\n",
    "Zoë\n0\n".as_bytes(),
    b"",
    b"Jo\n",
    b"J\xffo\n0\n",
    b"\xe2a\n0\n",
    b"Jo\n0\xe2\x80",
    b"Jo\n0\nnext\n",
    b"Jo\r\n0\r\nnext\n",
    b"Jo\n0 next\n",
];

const EXIT: [&str; 4] = ["scanln:string"; 4];
const DICE: [&str; 3] = ["scanln:int", "scanln:string", "scanln:int"];

const PATTERNS: [(&[&str], &[u8]); 13] = [
    (&["scan:int,int,int,int"], b"1 2 -1 4\n"),
    (&["scan:int,int,int,int"], b"010 2 -1 4\n"),
    (&["scan:int,int,int,int"], b"1x2 3 4\n"),
    (&["scan:int"], b"010\n"),
    (&["scan:int"], b"12x\n"),
    (&["scanln:"], b"\nnext\n"),
    (&["scanln:"], b"abc\nnext\n"),
    (&EXIT, b"\nquit\n"),
    (&EXIT, b"go now\nagain\n"),
    (&DICE, b"6\n\n4\n"),
    (&DICE, b"010\nn\n4\n"),
    (&DICE, b"6 7\nn\n4\n"),
    (&DICE, b"\nY\n4\n"),
];

const TYPES: [&str; 15] = [
    "int8", "int16", "int32", "int64", "int", "uint8", "uint16", "uint32", "uint64", "uint",
    "float32", "float64", "bool", "string", "bytes",
];

const WORDS: &str = "
    0 -0 +0 1 -1 +1 7 08 -08 0_8 128 -128 -129 127 255 256 -256 32767 32768 65535 65536
    2147483647 -2147483648 2147483648 4294967295 4294967296 9223372036854775807
    9223372036854775808 -9223372036854775808 -9223372036854775809 18446744073709551615
    18446744073709551616 99999999999999999999__9 9999999999999999999_ 9999999999999999999
    0x 0X 0b 0o 0b2 0b_1 0o_7 0x_ 0x__1 0xFf -0x80 -0x_80 0xg 0b12 0_ _ __ -_1 1_ 1__0 + - -- +- 1-1
    . 5. .5 -.5 1.5e3 1e 1e+ 1E-2 1e400 -1e400 1e-400 1e39 3.4028236e38 1_0.2_5 1_.5 1._5 1e_5 1e1_0
    0x1p4 0x1P-4 0x1.8p1 0x.8p1 0x.p1 0x1 0x1.8 0x1p 0x1p2000 0x1p-2000 0x1p-1074 0x1p-1075 0x3p-1075
    0x1.fffffffffffff8p1023 0x1.fffffffffffff7p1023 0x1.00000000000008p0 0x1.000000000000080001p0
    0x1.ffffffp127 0x1.fffffep127 0x1p-149 0x1p-150 0x1.8p-149 0x123456789abcdef01234p-3 0x1_0p1_0
    0x1p99999999999999999999 0x0p99999999999999999999 1p4 1.2p4 1.2P4 1p 1p+ 1p-1074 3p-1075 -3p-1076
    1p99999999999999999999 1p1_0 1_0p1 0p5 1.2.3p4 5e-324p1 1e400p1 1p2000 -1p2000
    nan NaN +nan na nax na5 inf -Inf +INF infinity in in5 nainf 0x1.8.8 0e5 00012.5 1e5e5
    t T tr tru true TRUE tRuE truex trux f F fa fals false FALSE falze yes 2 1 0 10 $ é \u{2003} \u{85} \u{a0}
    \u{1680}x \u{180e} \u{feff}5 😀 a\"b\\c 日本
";

struct Outcome {
    output: String,
    left: Vec<u8>,
}

#[derive(Clone, Copy, Debug)]
enum Source {
    File,
    Pipe,
}

fn run(program: &Path, calls: &[&str], source: Source, typed: &[u8]) -> Outcome {
    let (stdin, mut rest): (Stdio, Box<dyn Read>) = match source {
        Source::File => {
            let test = std::thread::current().name().map(str::to_string);
            let path = program.with_extension(test.expect("a test's own thread"));
            std::fs::write(&path, typed).expect("a file to type from");
            let file = File::open(path).expect("the file just written");
            let shared = file.try_clone().expect("a second handle");
            (file.into(), Box::new(shared))
        }
        Source::Pipe => {
            let (reader, mut writer) = io::pipe().expect("a pipe");
            let shared = reader.try_clone().expect("a second reader");
            let typed = typed.to_vec();
            std::thread::spawn(move || writer.write_all(&typed));
            (reader.into(), Box::new(shared))
        }
    };
    let ran = Command::new(program)
        .args(calls)
        .stdin(stdin)
        .output()
        .expect("a probe that starts");
    assert!(ran.status.success(), "{program:?} {calls:?} {ran:?}");
    let mut left = Vec::new();
    rest.read_to_end(&mut left).expect("what the probe left");
    Outcome {
        output: String::from_utf8(ran.stdout).expect("text"),
        left,
    }
}

fn compare(calls: &[&str], source: Source, typed: &[u8]) {
    let [go, rust] = PROGRAMS
        .each_ref()
        .map(|program| run(program, calls, source, typed));
    let input = String::from_utf8_lossy(typed);
    for (go, rust) in go.output.lines().zip(rust.output.lines()) {
        assert_eq!(rust, go, "{calls:?} from a {source:?} with {input:?}");
    }
    assert_eq!(
        rust.output, go.output,
        "{calls:?} from a {source:?} with {input:?}"
    );
    assert_eq!(
        rust.left, go.left,
        "{calls:?} from a {source:?} leaves of {input:?}"
    );
}

fn compare_both(calls: &[&str], typed: &[u8]) {
    compare(calls, Source::File, typed);
    compare(calls, Source::Pipe, typed);
}

#[test]
fn slot_machine() {
    for game in GAMES {
        compare_both(&["slots"], game);
    }
    for bet in BETS {
        compare_both(&["slots"], format!("Jo\n{bet}\n0\n").as_bytes());
    }
}

#[test]
fn other_programs() {
    for (calls, typed) in PATTERNS {
        compare_both(calls, typed);
    }
}

#[test]
fn waiting_for_enter() {
    let inputs = include_str!("bare_scanln.txt");
    assert_eq!(inputs.lines().count(), 482);
    for input in inputs.lines() {
        let typed: Vec<u8> = (0..input.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&input[i..i + 2], 16).expect("two hex digits"))
            .collect();
        compare_both(&["scanln:"], &typed);
    }
}

#[test]
fn every_type_reads_every_word() {
    for separator in [" ", "\n", "\r\n"] {
        let typed = WORDS
            .split(' ')
            .map(str::trim)
            .collect::<Vec<_>>()
            .join(separator);
        for t in TYPES {
            compare_both(&[&format!("1000*scan:{t}")], typed.as_bytes());
            compare_both(&[&format!("1000*scanln:{t}")], typed.as_bytes());
        }
    }
}

fn compare_floats(words: &[String]) {
    let calls = words.len();
    for t in ["float32", "float64"] {
        compare_both(&[&format!("{calls}*scan:{t}")], words.join("\n").as_bytes());
    }
}

#[test]
fn numbers_with_thousands_of_digits() {
    let zeros = "0".repeat(30_000);
    let ones = "1".repeat(20_000);
    let words = [
        format!("0.{zeros}1e30001"),
        format!("1{zeros}e-30000"),
        format!("1{zeros}e-100000"),
        format!("{ones}e-19999"),
        format!("0x1{zeros}p-120000"),
        format!("0x1{zeros}p-12000"),
        format!("0x.{zeros}1p120004"),
        format!("0x{ones}p-79996"),
        format!("1e{zeros}5"),
        format!("0x1p-{zeros}5"),
        format!("1p{zeros}5"),
    ];
    compare_floats(&words);
}

#[test]
fn exponents_past_every_limit() {
    let mut words = Vec::new();
    for number in [
        "1", "-1", "2", "-2", "3.5", "0.5", "0", "-0", "5e-324", "1e300", "0x8", "-0x8", "0x.01",
        "0x0",
    ] {
        for exponent in [
            "9223372036854775807",
            "9223372036854775806",
            "9223372036854775808",
            "9223372036854774784",
            "-9223372036854775808",
            "-9223372036854775807",
            "-9223372036854775809",
            "-9223372036854774700",
            "9999",
            "10000",
            "99999",
            "100000",
            "-100000",
            "1023",
            "1024",
            "-1074",
            "-1075",
            "-1076",
        ] {
            words.push(format!("{number}p{exponent}"));
        }
    }
    compare_floats(&words);
}

#[test]
fn several_values_at_once() {
    let typed = WORDS.split_whitespace().collect::<Vec<_>>();
    for group in [2, 3] {
        let lines = typed
            .chunks(group)
            .map(|words| words.join(" "))
            .collect::<Vec<_>>()
            .join("\n");
        for types in [
            "int,string",
            "string,int",
            "float64,uint8",
            "bool,float32,string",
            "string,bool,int8",
            "int,int",
        ] {
            compare_both(&[&format!("500*scan:{types}")], lines.as_bytes());
            compare_both(&[&format!("500*scanln:{types}")], lines.as_bytes());
        }
    }
}

#[test]
fn input_that_ends_inside_a_value() {
    let endings: [&[u8]; 16] = [
        b"",
        b" ",
        b"\n",
        b"5",
        b"-",
        b"0",
        b"0x",
        b"t",
        b"tr",
        b"fal",
        b"1.",
        b"1e",
        b"n",
        b"i",
        b"\xf0\x9f\x98",
        b"5\r",
    ];
    for ending in endings {
        for t in ["int", "uint8", "float64", "bool", "string"] {
            compare(&[&format!("3*scan:{t}")], Source::Pipe, ending);
            compare(
                &[&format!("scanln:{t},{t}"), "scanln:"],
                Source::Pipe,
                ending,
            );
        }
    }
}

#[test]
fn malformed_text() {
    let mut random = 1_u32;
    let mut next = |bound: usize| {
        random ^= random << 13;
        random ^= random >> 17;
        random ^= random << 5;
        random as usize % bound
    };
    let bytes = b"0123456789abcdefxXpPeEnNiItTrRuUlLsS+-__..  \n\r\t\x00\x1a\x80\x9f\xa0\xbf\xc2\xe2\xed\xf0\xf4\xff";
    let typed: Vec<u8> = (0..20_000).map(|_| bytes[next(bytes.len())]).collect();
    for t in TYPES {
        compare(&[&format!("20000*scan:{t}")], Source::Pipe, &typed);
        compare(&[&format!("20000*scanln:{t},{t}")], Source::File, &typed);
    }
}

#[cfg(unix)]
#[test]
fn input_that_cannot_be_read() {
    let [go, rust] = PROGRAMS.each_ref().map(|program| {
        let folder = File::open(".").expect("this folder");
        let ran = Command::new(program)
            .args(["scan:int", "scanln:"])
            .stdin(folder)
            .output()
            .expect("a probe that starts");
        String::from_utf8(ran.stdout).expect("text")
    });
    assert!(go.contains("read /dev/stdin"), "{go}");
    assert_eq!(rust, go);
}

#[cfg(unix)]
#[test]
fn input_that_does_not_block() {
    use std::os::fd::OwnedFd;
    use std::os::unix::net::UnixStream;
    use std::time::Duration;

    let [go, rust] = PROGRAMS.each_ref().map(|program| {
        let (stdin, mut keys) = UnixStream::pair().expect("two sockets");
        stdin
            .set_nonblocking(true)
            .expect("a socket that does not block");
        let child = Command::new(program)
            .args(["2*scan:int"])
            .stdin(OwnedFd::from(stdin))
            .stdout(Stdio::piped())
            .spawn()
            .expect("a probe that starts");
        std::thread::sleep(Duration::from_millis(200));
        keys.write_all(b"12 ").expect("a listening probe");
        drop(keys);
        let ran = child.wait_with_output().expect("a probe that ends");
        String::from_utf8(ran.stdout).expect("text")
    });
    assert!(go.starts_with("1 <nil> false 12\n"), "{go}");
    assert_eq!(rust, go);
}
