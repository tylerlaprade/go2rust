mod common;

#[cfg_attr(unix, path = "common/terminal_unix.rs")]
#[cfg_attr(windows, path = "common/terminal_windows.rs")]
mod terminal;

use common::PROGRAMS;
use std::process::{Command, Stdio};
use terminal::{END_OF_INPUT, ENTER, Terminal};

fn run(calls: &[&str], press: impl Fn(&Terminal)) -> [String; 2] {
    PROGRAMS.each_ref().map(|program| {
        let terminal = Terminal::open();
        let child = Command::new(program)
            .args(calls)
            .stdin(terminal.stdin())
            .stdout(Stdio::piped())
            .spawn()
            .expect("a probe that starts");
        press(&terminal);
        terminal.press(&END_OF_INPUT.repeat(50));
        let ran = child.wait_with_output().expect("a probe that ends");
        assert!(ran.status.success(), "{program:?} {ran:?}");
        String::from_utf8(ran.stdout).expect("text")
    })
}

#[test]
fn keys_and_end_of_input() {
    let games = [
        "Jo\n0\n",
        "Jo\n^0\n",
        "Jo\n5\n^^0\n",
        "^Jo\n0\n",
        "Jo Li\n0\n",
        "Jo\n\n\n10 20\n0\n",
        "Zoë😀\n010\n0\n",
        "Jo\n5^0\n^0\n",
        "J^o\n0\n",
    ];
    for game in games {
        let keys = game.replace('^', END_OF_INPUT).replace('\n', ENTER);
        let [go, rust] = run(&["slots"], |terminal| terminal.press(&keys));
        assert!(
            go.contains("BET=") || go.contains("Invalid bet"),
            "{game:?} {go}"
        );
        assert_eq!(rust, go, "{game:?}");

        for calls in [
            ["6*scanln:string,int", "3*scan:string"],
            ["5*scanln:", "scanln:string"],
            ["scanln:", "9*scan:string"],
        ] {
            let [go, rust] = run(&calls, |terminal| terminal.press(&keys));
            assert_eq!(rust, go, "{calls:?} {game:?}");
        }
    }
}

#[cfg(windows)]
#[test]
fn half_a_surrogate_pair() {
    const HIGH: u16 = 0xD83D;
    const LOW: u16 = 0xDE00;
    const A: u16 = 0x61;
    const SPACE: u16 = 0x20;
    const CTRL_Z: u16 = 0x1A;
    const RETURN: u16 = 0x0D;

    let [go, _] = run(&["scan:int", "scan:string"], |terminal| {
        terminal.press_units(&[HIGH, A, RETURN]);
    });
    assert!(go.ends_with("1 <nil> false [a]\n"), "{go}");

    let typed: [&[u16]; 9] = [
        &[HIGH, A, A, RETURN],
        &[LOW, A, A, RETURN],
        &[HIGH, HIGH, LOW, A, RETURN],
        &[LOW, HIGH, LOW, A, RETURN],
        &[HIGH, HIGH, HIGH, A, RETURN],
        &[A, HIGH, SPACE, A, RETURN],
        &[A, HIGH, RETURN, A, RETURN],
        &[HIGH, CTRL_Z, A, RETURN],
        &[HIGH, LOW, A, RETURN],
    ];
    for units in typed {
        for calls in [
            ["scan:int", "4*scan:string"],
            ["2*scan:int", "4*scan:string"],
            ["3*scanln:", "4*scanln:string"],
            ["scanln:string,int", "4*scan:string"],
        ] {
            let [go, rust] = run(&calls, |terminal| terminal.press_units(units));
            assert_eq!(rust, go, "{calls:?} {units:x?}");
        }
    }
}
