set -u
go_one=$1; ours=$2; name=$3; bad=0; T=$(mktemp -d)
root=/sys/fs/cgroup/limits-$$; sudo mkdir $root; echo +cpu | sudo tee /sys/fs/cgroup/cgroup.subtree_control > /dev/null
inside() { local folder=$1; shift; sudo bash -c 'echo $$ > "$1/cgroup.procs"; shift; exec "$@"' _ "$folder" "$@"; }
both() {
  local what=$1; shift; local which
  for which in go ours; do local exe=$go_one; [ $which = ours ] && exe=$ours; "$@" "$exe" "${extra[@]}" > $T/$which 2>&1; echo "exit $?" >> $T/$which; done
  if cmp -s $T/go $T/ours; then echo "same  $name $what: $(tr '\n' ';' < $T/go)"; else bad=1; echo "DIFFERS $name $what"; diff $T/go $T/ours; fi
}
extra=(); both none env
for v in 3 0 -1 abc +2 99999999999 4294967298 1_0 ""; do both "GOMAXPROCS=$v" env "GOMAXPROCS=$v"; done
both "one cpu" taskset -c 0; both "three cpus" taskset -c 0-2
for max in "50000 100000" "150000 100000" "200000 100000" "250000 100000" "900000 100000" "max 100000" "30000 10000"; do
  echo "$max" | sudo tee $root/cpu.max > /dev/null
  both "max $max" inside $root
  for g in containermaxprocs=0 containermaxprocs=1 containermaxprocs=x updatemaxprocs=0 updatemaxprocs=1 containermaxprocs=0,updatemaxprocs=0; do both "max $max $g" inside $root env GODEBUG=$g; done
done
echo "300000 100000" | sudo tee $root/cpu.max > /dev/null
both "max 3 on two cpus" inside $root taskset -c 0-1; both "max 3 asked 7" inside $root env GOMAXPROCS=7
sudo mkdir $root/below; both "a limit above, none here" inside $root/below
changes() { (sleep 3; echo "$2" | sudo tee $root/cpu.max > /dev/null; sleep 3; echo "$3" | sudo tee $root/cpu.max > /dev/null) & local c=$!; echo "$1" | sudo tee $root/cpu.max > /dev/null; shift 3; inside $root "$@"; wait $c; }
for mode in follow busy chosen; do extra=($mode); both "$mode" changes "300000 100000" "200000 100000" "max 100000"; both "$mode, no updates" changes "300000 100000" "200000 100000" "max 100000" env GODEBUG=updatemaxprocs=0; done
extra=(follow); both "follow, asked 2" changes "300000 100000" "200000 100000" "max 100000" env GOMAXPROCS=2
moved() { "$@" & local p=$!; sleep 3; taskset -apc 0-1 $p > /dev/null; sleep 3; taskset -apc 0-3 $p > /dev/null; wait $p; }
both "follow, cpus taken" moved
extra=(raise); both raise env
v1=$T/v1; mkdir -p $v1/box/deep; extra=()
for pair in "150000 100000" "-1 100000" "50000 100000" "250000 100000"; do
  echo ${pair% *} > $v1/box/deep/cpu.cfs_quota_us; echo ${pair#* } > $v1/box/deep/cpu.cfs_period_us
  printf '9:memory:/x\n4:cpu,cpuacct:/box/deep\n0::/other\n' > $T/cgroup; printf '30 24 0:26 / %s rw,nosuid shared:9 - cgroup cgroup rw,cpu,cpuacct\n' $v1 > $T/mountinfo
  both "version 1, $pair" sudo unshare -m bash -c 'mount --bind "$1" /proc/$$/cgroup && mount --bind "$2" /proc/$$/mountinfo || exit 9; shift 2; exec "$@"' _ $T/cgroup $T/mountinfo
done
sudo rmdir $root/below $root
exit $bad
