//! The Go toolchain the program is translated with: runtime.GOROOT and
//! runtime.Version report it, as a Go binary reports the toolchain that
//! built it. And the collector, Boehm GC (libgc), linked in.

use std::path::Path;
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
    link_collector();
}

fn link_collector() {
    if let Ok(out) = Command::new("pkg-config").args(["--libs-only-L", "bdw-gc"]).output() {
        if out.status.success() {
            for flag in String::from_utf8_lossy(&out.stdout).split_whitespace() {
                if let Some(dir) = flag.strip_prefix("-L") {
                    println!("cargo:rustc-link-search=native={dir}");
                }
            }
            println!("cargo:rustc-link-lib=dylib=gc");
            return;
        }
    }
    for dir in ["/opt/homebrew/lib", "/usr/local/lib"] {
        if Path::new(dir).join("libgc.dylib").exists() {
            println!("cargo:rustc-link-search=native={dir}");
            println!("cargo:rustc-link-lib=dylib=gc");
            return;
        }
    }
    for dir in ["/usr/lib/x86_64-linux-gnu", "/usr/lib/aarch64-linux-gnu", "/usr/lib64", "/usr/lib"] {
        let lib = Path::new(dir).join("libgc.so.1");
        if lib.exists() {
            // Link through a development link of our own.
            let out = std::env::var("OUT_DIR").unwrap();
            let link = Path::new(&out).join("libgc.so");
            let _ = std::fs::remove_file(&link);
            std::os::unix::fs::symlink(&lib, &link).expect("go2rust: cannot link libgc");
            println!("cargo:rustc-link-search=native={out}");
            println!("cargo:rustc-link-lib=dylib=gc");
            return;
        }
    }
    panic!("go2rust: the runtime needs Boehm GC (libgc); install it with `apt install libgc-dev` or `brew install bdw-gc`");
}
