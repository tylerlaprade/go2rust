mod common;

#[cfg_attr(unix, path = "common/closed_unix.rs")]
#[cfg_attr(windows, path = "common/closed_windows.rs")]
mod closed;

use common::PROGRAMS;
use std::path::Path;
use std::process::{Command, Stdio};

const CALLS: [&str; 5] = [
    "2*scanln:",
    "scan:",
    "scan:int",
    "scanln:string,int",
    "2*scanln:",
];

fn compare(command: fn(&Path) -> Command) {
    let [go, rust] = PROGRAMS.each_ref().map(|program| {
        let ran = command(program).args(CALLS).output().expect("a probe");
        assert!(ran.status.success(), "{ran:?}");
        String::from_utf8(ran.stdout).expect("text")
    });
    assert_eq!(go.lines().count(), 7);
    assert_eq!(rust, go);
}

#[test]
fn no_standard_input() {
    compare(closed::command);
}

#[test]
fn empty_device() {
    compare(|program| {
        let mut command = Command::new(program);
        command.stdin(Stdio::null());
        command
    });
}
