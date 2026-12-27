"$@" & p=$!
most=0
while kill -0 $p 2>/dev/null; do
  kb=$(ps -o rss= -p $p | tr -d ' '); [ "${kb:-0}" -gt 5000000 ] && { echo "over 5 GB, killed"; kill -9 $p; }
  [ "${kb:-0}" -gt $most ] && most=$kb
  if [ -n "$COUNT" ]; then m=$(wc -l < /proc/$p/maps 2>/dev/null); [ "${m:-0}" -gt "${mappings:-0}" ] && mappings=$m; fi
  sleep 0.1
done
wait $p; code=$?
echo "most memory $((most / 1024)) MB${COUNT:+, most mappings $mappings}"
exit $code
