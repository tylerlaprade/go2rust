#!/bin/bash
set -u
root=$PWD
export CARGO_INCREMENTAL=0
say() { echo "RES $*"; }
case "$RUNNER_OS" in
  macOS) brew list bdw-gc 2>/dev/null | head -1 | sed 's/^/RES brew has bdw-gc: /'; find /usr/local/lib /opt/homebrew/lib -name 'libgc.*' 2>/dev/null | sed 's/^/RES installed: /' ;;
  Linux) find /usr/lib /lib -name 'libgc.so*' 2>/dev/null | sed 's/^/RES installed: /'; cc --version | head -1 | sed 's/^/RES cc /' ;;
  Windows) say "VCPKG_ROOT is '${VCPKG_ROOT:-}'" ;;
esac
cargo --version | sed 's/^/RES /'

cp -R rt/gc ../gc-alone
cd ../gc-alone || exit 1
cargo fetch 2>/dev/null
SECONDS=0
cargo build --release 2>&1 | tail -30; code=${PIPESTATUS[0]}
say "collector and its build tools, exit $code: ${SECONDS}s"
[[ $code == 0 ]] || exit 1
touch build.rs
start=$(date +%s%N 2>/dev/null); start=${start%N}
cargo build --release 2>&1 | tail -1 | sed 's/^/RES collector alone: /'
find target -name 'libgc.a' -o -name 'gc.lib' | while read -r f; do say "$(basename "$f") $(wc -c < "$f") bytes"; done

cd "$root/trial-gc/way3" || exit 1
cargo build --release 2>&1 | grep -E -A8 "^error|Finished" | sed 's/^/RES way3 /'
suffix=
[[ $RUNNER_OS == Windows ]] && suffix=.exe
for p in "lru 2000" "tree 2000" "trees 100"; do
  say "way3 $p: $(./target/release/alone$suffix $p | tr -d '\r')"
done
cargo build --release --features live 2>&1 | tail -30
for p in "lru 2000" "tree 2000" "conn 5000" "callback 100000" "fib 20000" "hooks 1000"; do
  say "way3 $p: $(./target/release/alone$suffix $p live | tr -d '\r')"
done
say "way3 list: $(./target/release/alone$suffix list 300000 | tr -d '\r') kept: $(./target/release/alone$suffix kept 50000 | tr -d '\r')"

cd "$root/trial-gc/threads/sched" || exit 1
fail=0
[[ $RUNNER_OS == Windows ]] && export RUSTFLAGS="-C target-feature=+crt-static"
cargo build --release 2>&1 | grep -E -A8 '^error' | sed 's/^/RES sched /'
for i in 1 2 3 4 5; do
  for p in "pipeline 20000" "cache 100000" "trees 300" "short 2000"; do
    out=$(./target/release/sched$suffix ${p% *} ${p#* } 2>&1 | tr -d '\r' | tail -3)
    say "sched $out"
    [[ $out == *"wrong 0"* ]] || fail=1
  done
done
unset RUSTFLAGS
cd "$root" || exit 1
X=XFAIL
RULES_WORK="$root/../fixtures" RULES_TIMEOUT=60s tools/rules_fixtures.sh hello_world $X/cyclic_garbage_is_collected $X/cleanups_run_after_collection $X/finalizers_run_after_collection $X/finalizers_run_when_only_function_values_remain $X/exec_commands_from_several_goroutines $X/fifty_thousand_waiting_goroutines $X/goroutines_read_a_map_filtered_in_a_range $X/deep_recursion_on_main_and_goroutines > ../log 2>&1 || fail=1
sed 's/^/RES FIX /' ../log | cut -c1-600 | tail -40
hello=$(find "$root/../fixtures" -type f \( -name hello_world -o -name hello_world.exe \) | head -1)
say "hello is $hello"
case "$RUNNER_OS" in
  macOS) otool -L "$hello" | tail -n +2 | sed 's/^/RES links /' ;;
  Linux) ldd "$hello" | sed 's/^/RES links /' ;;
esac
(cd rt && cargo test --release) > ../rtlog 2>&1; code=$?; say "runtime tests exit $code"; [[ $code == 0 ]] || fail=1
grep -E 'test result|FAILED|^error|: freed|exit' ../rtlog | head -20 | sed 's/^/RES RT /'
exit $fail
