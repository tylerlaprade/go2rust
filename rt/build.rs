//! The Go toolchain the program is translated with: runtime.GOROOT and
//! runtime.Version report it, as a Go binary reports the toolchain that
//! built it.

use std::process::Command;

fn main() {
    let out = Command::new("go").args(["env", "GOROOT", "GOVERSION"]).output();
    let (root, version) = match out {
        Ok(o) if o.status.success() => {
            let text = String::from_utf8_lossy(&o.stdout).into_owned();
            let mut lines = text.lines();
            (lines.next().unwrap_or("").to_string(), lines.next().unwrap_or("").to_string())
        }
        _ => (String::new(), String::new()),
    };
    println!("cargo:rustc-env=GO2RUST_GOROOT={root}");
    println!("cargo:rustc-env=GO2RUST_GOVERSION={version}");
    println!("cargo:rerun-if-env-changed=GOROOT");
    println!("cargo:rerun-if-env-changed=PATH");
}
