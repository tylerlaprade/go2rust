#!/bin/bash
root=$PWD
work=$(dirname "$root")/w
mkdir -p "$work"
export CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=line-tables-only
sysctl -n hw.memsize hw.ncpu
built=()
make_one() {
  tree="$work/$1"
  mkdir -p "$tree"
  git archive "$2" | tar -x -C "$tree"
  mkdir -p "$tree/tests/modules/wal"
  cp "$root/tests/modules/wal/main.go" "$tree/tests/modules/wal/main.go"
  (cd "$tree" && go build -o "$work/tr-$1" ./cmd/go2rust) || return
  (cd "$tree/tests/modules" && go build -o "$work/run-go" ./wal && "$work/tr-$1" -runtime "$tree/rt" -cache "$work/c-$1" ./wal "$work/m-$1") > "$work/log-$1" 2>&1 || { echo "$1 does not translate"; tail -5 "$work/log-$1" | cut -c1-300; return; }
  (cd "$work/m-$1" && CARGO_TARGET_DIR="$work/t-$1" cargo build -q) > "$work/log-$1" 2>&1 || { echo "$1 does not compile"; grep -E '^error' "$work/log-$1" | head -8 | cut -c1-300; return; }
  find "$work/t-$1/debug" -maxdepth 1 -type f -perm -u+x -exec cp {} "$work/run-$1" \;
  rm -rf "$work/t-$1" "$work/m-$1"
  built+=("$1")
  echo "$1 built at $SECONDS s"
}
make_one without b0342fafa1dacc2cb6772bc4c1497aba10cbc4c8
make_one with 1a962c7b3
[[ ${#built[@]} == 2 ]] || exit 1
python3 "$root/trial-shared-pages/rounds.py" "$work" go "${built[@]}"
