use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::LazyLock;

pub static PROGRAMS: LazyLock<[PathBuf; 2]> = LazyLock::new(|| [go_probe(), rust_probe()]);

fn go_probe() -> PathBuf {
    let probe = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(env!("CARGO_CRATE_NAME"))
        .with_extension(env::consts::EXE_EXTENSION);
    let built = Command::new("go")
        .args(["build", "-p=2", "-o"])
        .arg(&probe)
        .arg("tests/go/probe/main.go")
        .status()
        .expect("these tests need Go");
    assert!(built.success());
    probe
}

fn rust_probe() -> PathBuf {
    let probe = Path::new("examples/probe").with_extension(env::consts::EXE_EXTENSION);
    env::current_exe()
        .expect("this test's own path")
        .ancestors()
        .map(|folder| folder.join(&probe))
        .find(|probe| probe.exists())
        .expect("the example, which cargo test builds")
}
