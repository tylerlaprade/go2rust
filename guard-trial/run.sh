#!/bin/bash
root=$PWD
go build -o emitter ./cmd/go2rust-rules || exit 1
limit() { perl -e 'alarm shift; exec @ARGV' "$@"; }
for kind in fixed before; do
  [[ $kind == before ]] && { git apply guard-trial/without.patch || exit 1; }
  for p in shift moves crash2; do
    ./emitter -runtime rt -cache "$root/cache" guard-trial/$p "$root/out/$p" || exit 1
    (cd out/$p && cargo build -q --release --target-dir "$root/target") > build.txt 2>&1 || { tail -20 build.txt; exit 1; }
    exe=target/release/$p
    case $p in
      shift) args=300; n=20 ;;
      moves) args=2000; n=20 ;;
      crash2) args=once-func; n=200 ;;
    esac
    for i in $(seq $n); do
      out=$(limit 60 $exe $args 2>&1); code=$?
      echo "$kind $p exit=$code $(echo "$out" | head -3 | cut -c1-90 | sed 's/[0-9][0-9][0-9]*/N/g' | tr '\n' '|')"
    done | sort | uniq -c
  done
done
