#!/bin/bash
root=$PWD
work=$(dirname "$root")/m
mkdir -p "$work"
suffix=""
[[ "$RUNNER_OS" == Windows ]] && suffix=.exe
limit() { if command -v timeout > /dev/null; then timeout 120 "$@"; else "$@"; fi; }
export CARGO_INCREMENTAL=0
export CARGO_TARGET_DIR="../t"
go build -o "$work/tr$suffix" ./cmd/go2rust || exit 1
cd tests/modules || exit 1
i=0
failed=0
for dir in */; do
  name=${dir%/}
  i=$((i + 1))
  [[ $((i % 4)) == "$SHARD" ]] || continue
  if ! go build -o "$work/$name-go$suffix" "./$name" > "$work/log" 2>&1; then
    echo "MOD $name GO DOES NOT BUILD"
    tail -5 "$work/log" | sed 's/^/MOD   /'
    continue
  fi
  limit "$work/$name-go$suffix" > "$work/$name.want" 2> "$work/$name.want-err"
  want=$?
  if ! "$work/tr$suffix" -targets "$(go env GOOS)/$(go env GOARCH)" -runtime "$root/rt" -cache "$work/c" "./$name" "$work/m_$name" > "$work/log" 2>&1; then
    failed=1
    echo "MOD $name DOES NOT TRANSLATE"
    tail -5 "$work/log" | cut -c1-300 | sed 's/^/MOD   /'
    continue
  fi
  if ! (cd "$work/m_$name" && cargo build -q) > "$work/log" 2>&1; then
    failed=1
    echo "MOD $name DOES NOT COMPILE"
    grep -E '^error' "$work/log" | head -8 | cut -c1-300 | sed 's/^/MOD   /'
    continue
  fi
  limit "$work/t/debug/m_$name$suffix" > "$work/$name.got" 2> "$work/$name.got-err"
  got=$?
  if [[ "$want" == "$got" ]] && cmp -s "$work/$name.want" "$work/$name.got"; then
    echo "MOD $name same, status $got, $(wc -c < "$work/$name.want") bytes"
  else
    failed=1
    echo "MOD $name DIFFERENT, status $want and $got"
    diff "$work/$name.want" "$work/$name.got" | head -6 | cut -c1-300 | sed 's/^/MOD   /'
    head -4 "$work/$name.got-err" | cut -c1-300 | sed 's/^/MOD   stderr /'
  fi
  rm -rf "$work/m_$name"
done
exit "$failed"
