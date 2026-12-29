pub fn prepare() {}

pub fn read_from(_: &str) {
    println!("cargo:rustc-env=GO2RUST_CALLERS_LINE=0");
}
