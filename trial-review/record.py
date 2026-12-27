import collections, difflib, os, signal, subprocess, sys, time
program, want = sys.argv[1], open(sys.argv[2]).read()
end = time.time() + 75 * 60
shown = collections.Counter()
took = collections.defaultdict(list)
for turn in range(60):
    for late in ("20s", "100s"):
        if time.time() > end:
            break
        log = "overflows-%d-%s" % (turn, late)
        start = time.time()
        p = subprocess.Popen([program], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, start_new_session=True, env={**os.environ, "LATE": late, "LOG": log})
        try:
            out = p.communicate(timeout=300)[0].decode(errors="replace")
        except subprocess.TimeoutExpired:
            os.killpg(p.pid, signal.SIGKILL)
            out = p.communicate()[0].decode(errors="replace") + "HUNG"
        s = time.time() - start
        same = out == want
        took[late].append((round(s, 1), same))
        lines = open(log).read().splitlines() if os.path.exists(log) else []
        odd = [l for l in lines if '"overflow"]' in l and (l.split("\t")[3] != "exit status 2" or float(l.split("\t")[1]) > 5 or "stack overflow" not in l)]
        if not same or odd:
            print("== turn", turn, "limit", late, "took %.1f s" % s, "same" if same else "DIFFERS", flush=True)
            print("\n".join(list(difflib.unified_diff(want.splitlines(), out.splitlines(), "want", "got", lineterm="", n=1))[:40]))
            print("\n".join(odd[:12]))
            print(subprocess.run(["sysctl", "vm.swapusage", "kern.memorystatus_vm_pressure_level"], capture_output=True, text=True).stdout, flush=True)
for late, all in took.items():
    s = sorted(t for t, _ in all)
    print("COUNT", late, len(all), "differ", sum(not same for _, same in all), "median", s[len(s) // 2], "most", s[-1])
