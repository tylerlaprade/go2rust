#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
work=$(mktemp -d)
group=/sys/fs/cgroup/go2rust-limits-$$
wrong=0
compared=0

finish() {
  sudo rmdir "$group/below" "$group" 2>/dev/null || true
  sudo rm -rf "$work"
}
trap finish EXIT

system=linux/$(go env GOARCH)
go build -o "$work/translator" ./cmd/go2rust
for version in 1.24 1.27; do
  program=$work/program-$version
  mkdir "$program"
  cp tools/processor_limits/limits_linux.go "$program"
  printf 'module limits\n\ngo %s\n' "$version" > "$program/go.mod"
  (cd "$program" && go build -o "$work/go-$version" .)
  "$work/translator" -runtime rt -cache "$work/cache" -targets "$system" "$program" "$work/limits"
  if ! (cd "$work/limits" && CARGO_TARGET_DIR=$work/target cargo build -q --release) 2> "$work/cargo.txt"; then
    cat "$work/cargo.txt"
    exit 1
  fi
  cp "$work/target/release/limits" "$work/rust-$version"
  rm -r "$work/limits"
done

sudo mkdir "$group"
echo +cpu | sudo tee /sys/fs/cgroup/cgroup.subtree_control > /dev/null

limit() {
  echo "$1" | sudo tee "$group/cpu.max" > /dev/null
}

inside() {
  local folder=$1
  shift
  sudo bash -c 'echo $$ > "$1/cgroup.procs"; shift; exec "$@"' _ "$folder" "$@"
}

image=ubuntu:$(lsb_release -rs)
tools/retry.sh sudo docker pull -q "$image"

in_a_container() {
  local limits=$1
  shift
  sudo docker run --rm "$limits" -v "$work:$work:ro" -v /usr/lib:/usr/lib:ro "$image" "$@"
}

change_limits() {
  sleep 3
  limit "200000 100000"
  sleep 3
  limit "max 100000"
}

while_limits_change() {
  limit "300000 100000"
  change_limits &
  local changes=$!
  local status=0
  "$@" || status=$?
  wait "$changes"
  return "$status"
}

same() {
  local version=$1 mode=$2 expected=$3 language
  shift 3
  for language in go rust; do
    "$@" "$work/$language-$version" "$mode" > "$work/$language.txt" 2>&1 || echo "exit $?" >> "$work/$language.txt"
  done
  compared=$((compared + 1))
  if ! grep -q -- "$expected" "$work/go.txt"; then
    wrong=1
    echo "NOT TESTED: Go $version, $mode, $*: Go did not print \"$expected\""
    cat "$work/go.txt"
  elif ! diff "$work/go.txt" "$work/rust.txt" > "$work/difference.txt"; then
    wrong=1
    echo "DIFFERS: Go $version, $mode, $*"
    cat "$work/difference.txt"
  fi
}

all=$(nproc)
if [[ "$all" -lt 4 ]]; then
  echo "this check needs 4 processors and has $all"
  exit 1
fi

for asked in 3 0 -1 abc +2 4294967298 ""; do
  same 1.27 report "processors $all" env "GOMAXPROCS=$asked"
done
same 1.27 raise "workers 4" env
same 1.27 narrow "workers 1 1" env
same 1.24 narrow "workers 1 1" env
same 1.27 report "processors 1 workers 1" taskset -c 0

while read -r max workers; do
  limit "${max/,/ }"
  same 1.24 report "processors $all workers $all" inside "$group"
  same 1.27 report "processors $all workers $workers $workers 0" inside "$group"
  same 1.27 report "processors $all workers $all $all 1" inside "$group" env GODEBUG=containermaxprocs=0
  same 1.24 report "processors $all workers $workers" inside "$group" env GODEBUG=containermaxprocs=1
  same 1.27 report "workers $workers" inside "$group" env GODEBUG=updatemaxprocs=0
done <<'LIMITS'
50000,100000 2
150000,100000 2
250000,100000 3
30000,10000 3
LIMITS

limit "300000 100000"
same 1.27 report "processors 2 workers 2" inside "$group" taskset -c 0-1
same 1.27 narrow "workers 1 1" inside "$group"
sudo mkdir "$group/below"
same 1.27 report "processors $all" inside "$group/below"
sudo rmdir "$group/below"

same 1.27 follow "now $all" while_limits_change inside "$group"
same 1.27 spin "now 2" while_limits_change inside "$group"
same 1.27 choose "chose 3 over 3" while_limits_change inside "$group"
same 1.27 follow "now 3" while_limits_change inside "$group" env GODEBUG=updatemaxprocs=0
same 1.24 follow "now $all" while_limits_change inside "$group"

same 1.27 report "processors $all workers 2" in_a_container "--cpus=1.5"
same 1.27 report "processors 2 workers 2" in_a_container "--cpuset-cpus=0-1"
same 1.24 report "processors $all workers $all" in_a_container "--cpus=1.5"

echo "compared $compared runs with Go's"
exit "$wrong"
