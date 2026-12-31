use std::fs::File;
use std::path::Path;
use std::process::Command;

const EXPORTS: &str = "\
function count
function is_eof
function scan_like_go
function scan_line_like_go
module go_input
struct Error
trait Value
";

#[test]
fn only_the_two_calls_and_what_they_need() {
    let target = Path::new(env!("CARGO_TARGET_TMPDIR")).join("exports");
    let documented = Command::new(env!("CARGO"))
        .args(["rustdoc", "--lib", "-j2", "--target-dir"])
        .arg(&target)
        .args(["--", "-Zunstable-options", "--output-format=json"])
        .arg("--document-hidden-items")
        .env("RUSTC_BOOTSTRAP", "1")
        .status()
        .expect("Cargo");
    assert!(documented.success());
    let docs = File::open(target.join("doc/go_input.json")).expect("a list of what is public");
    let listed = Command::new("go")
        .args(["run", "tests/go/exports/main.go"])
        .stdin(docs)
        .output()
        .expect("this test needs Go");
    assert!(listed.status.success(), "{listed:?}");
    assert_eq!(String::from_utf8_lossy(&listed.stdout), EXPORTS);
}
