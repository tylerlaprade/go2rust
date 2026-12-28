#!/bin/bash
set -u
say() { echo "RES $*"; }
mkdir ../published && cd ../published || exit 1
say "cmake: $(command -v cmake || echo none) clang: $(command -v clang || echo none) autoreconf: $(command -v autoreconf || echo none)"
for kind in cmake autotools; do
  mkdir "$kind"
  printf '[package]\nname = "p"\nversion = "0.1.0"\nedition = "2024"\n[dependencies]\nbdwgc-alloc = { version = "0.7", default-features = false, features = ["%s"] }\n[workspace]\n' "$kind" > "$kind/Cargo.toml"
  mkdir "$kind/src"
  printf 'use bdwgc_alloc::Allocator;\n#[global_allocator]\nstatic A: Allocator = Allocator;\nfn main() { unsafe { Allocator::initialize() }; let v: Vec<Vec<usize>> = (0..100).map(|i| vec![i; 1000]).collect(); println!("{}", v.iter().flatten().sum::<usize>()); }\n' > "$kind/src/main.rs"
  SECONDS=0
  (cd "$kind" && cargo run --release) > "$kind.log" 2>&1
  say "published crate with $kind: exit $? in ${SECONDS}s, $(grep -c Compiling "$kind.log") crates, says $(tail -1 "$kind.log" | cut -c1-120)"
  grep -m6 -E '^error|panicked|Unable|not found|CMake Error' "$kind.log" | cut -c1-240 | sed "s/^/RES   $kind /"
done
exit 0
