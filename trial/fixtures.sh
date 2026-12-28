#!/bin/bash
rustc --version | sed 's/^/FIX /'
xargs tools/rules_fixtures.sh < /tmp/names > results.txt
grep -v ' ok$' results.txt | sed 's/^/FIX /'
for set in GBE NOW; do
  echo "FIX $set ok $(grep ' ok$' results.txt | grep -c "^$set/")"
done
grep -E ' (translate|build|run)( |$)' results.txt | while read -r name kind _; do
  echo "FIX --- $name $kind"
  for part in translate build got; do
    file=$RULES_WORK/logs/$name/$part.txt
    [[ -f $file ]] && grep -v '^warning' "$file" | grep -m3 -E 'error|panic|fatal|rules:' | cut -c1-200 | sed 's/^/FIX    /'
  done
done
exit 0
