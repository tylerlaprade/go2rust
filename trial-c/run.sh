#!/bin/bash
root=$PWD
work=$(dirname "$root")/m
mkdir -p "$work"
export CARGO_INCREMENTAL=0
export CARGO_TARGET_DIR="$work/t"
go build -o "$work/tr.exe" ./cmd/go2rust || exit 1
failed=0
try() {
  local name=$1 dir=$2 package=$3
  (cd "$dir" && go build -o "$work/$name-go.exe" "$package") || { echo "FIX $name GO DOES NOT BUILD"; failed=1; return; }
  timeout 120 "$work/$name-go.exe" > "$work/$name.want" 2> "$work/$name.want-err"
  local want=$?
  if ! (cd "$dir" && "$work/tr.exe" -targets "$(go env GOOS)/$(go env GOARCH)" -runtime "$root/rt" -cache "$work/c" "$package" "$work/m_$name") > "$work/log" 2>&1; then
    failed=1
    echo "FIX $name DOES NOT TRANSLATE"
    tail -5 "$work/log" | cut -c1-300 | sed 's/^/FIX   /'
    return
  fi
  local profile
  for profile in dev release; do
    local flags=() folder=debug
    [[ $profile == release ]] && flags=(--release) folder=release
    if ! (cd "$work/m_$name" && cargo build -q "${flags[@]}") > "$work/log" 2>&1; then
      failed=1
      echo "FIX $name $profile DOES NOT COMPILE"
      grep -E '^error' "$work/log" | head -8 | cut -c1-300 | sed 's/^/FIX   /'
      continue
    fi
    local crate
    crate=$(awk -F'"' '/^name = / { print $2; exit }' "$work/m_$name/Cargo.toml")
    timeout 120 "$work/t/$folder/$crate.exe" > "$work/$name.got" 2> "$work/$name.got-err"
    local got=$?
    if [[ $want == "$got" ]] && diff "$work/$name.want" "$work/$name.got" > "$work/diff"; then
      echo "FIX $name $profile same, status $got, $(wc -c < "$work/$name.want") bytes"
    else
      failed=1
      echo "FIX $name $profile DIFFERENT, status $want and $got"
      head -8 "$work/diff" | cut -c1-300 | sed 's/^/FIX   /'
      head -4 "$work/$name.got-err" | cut -c1-300 | sed 's/^/FIX   stderr /'
    fi
  done
}
try calls_c "$root/cmd/go2rust/testdata/assembly_that_calls_c" .
try sqlite "$root/tests/modules" ./sqlite
tr -d '\r' < "$work/calls_c.want" | diff - "$root/cmd/go2rust/testdata/assembly_that_calls_c/expected_output.txt" | sed 's/^/FIX expected /'
exit "$failed"
