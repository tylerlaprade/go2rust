set -u
count() {
  label=$1 bin=$2 mode=$3 at=$4 runs=$5
  load=()
  if [ "$mode" = busy ]; then for i in 1 2 3 4; do (while :; do :; done) & load+=($!); done; fi
  seq "$runs" | xargs -P "$at" -I{} sh -c '"$0" | tr "\n" ";"; echo' "$bin" | sort | uniq -c | sort -rn > out.txt
  for p in ${load[@]+"${load[@]}"}; do kill "$p"; done
  wait 2>/dev/null
  echo "== $label, $mode, $at at a time, $runs runs"; cat out.txt
}
for v in go old new; do
  count "$v" "$PWD/$v-program" idle 1 200
  count "$v" "$PWD/$v-program" idle 16 3000
  count "$v" "$PWD/$v-program" busy 16 3000
done
