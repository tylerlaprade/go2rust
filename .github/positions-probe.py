from pathlib import Path
import struct
import json
p = Path("probe")
p.mkdir()
s = lambda b: struct.pack("<I", len(b)) + b
data = b"GOL2" + s(b"probe/main.rs") + s(b"probe") + s(b"test.go") + struct.pack("<I", 1)
data += s(b"main.main") + s(b"main") + struct.pack("<I",1) + s(b"test.go") + struct.pack("<I",1)
data += struct.pack("<IIHHI",1,17,0,0,1)
(p/"lines").write_bytes(data)
(p/"Cargo.toml").write_text("""[package]
name="probe"
version="0.0.1"
edition="2021"
build="../rt/positions/build.rs"
[[bin]]
name="probe"
path="main.rs"
[profile.release]
debug="line-tables-only"
[build-dependencies]
gort-positions={path="../rt/positions"}
""")
(p/"main.rs").write_text("""
#[used]
#[link_section="go_lines$m"]
static LINES:[u8;include_bytes!("lines").len()]=*include_bytes!("lines");
fn main() {
    println!("{}", std::hint::black_box(&LINES)[0]);
}
""")
