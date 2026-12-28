#!/bin/bash
top=$PWD
work=$(cd .. && pwd)/work
exe=
mkdir -p "$work"
if [[ $RUNNER_OS = Windows ]]; then
  exe=.exe
  top=$(cygpath -m "$top")
  work=$(cygpath -m "$work")
fi
go build -o "$work/go2rust$exe" ./cmd/go2rust || exit 1
mkdir -p "$work/before" "$work/after"
git archive "$BEFORE" rt > "$work/before.tar"
(cd "$work/before" && tar -xf ../before.tar)
cp -R rt "$work/after/rt"
for p in bench mem burst; do
  mkdir -p "$work/$p"
  cp "$top/trial-order/$p.go" "$work/$p/main.go"
  printf 'module trial%s\n\ngo 1.27\n' "$p" > "$work/$p/go.mod"
  (cd "$work/$p" && go build -o "$work/$p-go$exe" .)
  for v in before after; do
    (cd "$work/$p" && "$work/go2rust$exe" -runtime "$work/$v/rt" -cache "$work/cache-$v" . "$work/out-$v-$p") > "$work/log" 2>&1 || tail -20 "$work/log" | sed 's/^/FIX /'
    if ! (cd "$work/out-$v-$p" && CARGO_TARGET_DIR="$work/target-$v" cargo build -q --release) > "$work/log" 2>&1; then
      echo "FIX $v $p does not build"
      grep -a -A6 '^error' "$work/log" | head -30 | sed 's/^/FIX /'
    fi
    built=$(find "$work/target-$v/release" -maxdepth 1 -type f \( -name "*$p" -o -name "*$p.exe" \) | head -1)
    cp "$built" "$work/$p-$v$exe" && echo "FIX has $p-$v from $(basename "$built")"
  done
done
: > "$work/times"
for round in 1 2 3 4 5 6 7; do
  for v in go before after; do
    [[ $v = before && $round -gt 3 ]] && continue
    for p in bench burst; do
      "$work/$p-$v$exe" | tr -d '\r' | grep BENCH | sed "s/^BENCH/$v/" >> "$work/times"
    done
  done
done
PY=$(command -v python3 || command -v python)
"$PY" trial-order/table.py "$work/times"
"$PY" trial-order/mem.py go="$work/mem-go$exe" before="$work/mem-before$exe" after="$work/mem-after$exe" | sed 's/^/FIX /'
