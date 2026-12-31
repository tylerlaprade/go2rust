use std::path::Path;
use std::process::{Command, Stdio};

pub fn command(program: &Path) -> Command {
    let mut command = Command::new("sh");
    command
        .args(["-c", "exec \"$0\" \"$@\" <&-"])
        .arg(program)
        .stdin(Stdio::inherit());
    command
}
