import collections, re, subprocess, sys, threading, time
exe, expected, minutes, together = sys.argv[1], sys.argv[2], float(sys.argv[3]), int(sys.argv[4])
want = open(expected).read() if expected != "-" else None
end = time.time() + 60 * minutes
lock, counts, seen = threading.Lock(), collections.Counter(), collections.Counter()
def work():
    while time.time() < end:
        try:
            p = subprocess.run([exe] + sys.argv[5:], capture_output=True, text=True, errors="replace", timeout=150)
        except subprocess.TimeoutExpired:
            with lock: counts["timeout"] += 1
            continue
        good = p.returncode == 0 and (want is None or p.stdout == want)
        with lock:
            counts["good" if good else f"bad status {p.returncode}"] += 1
            for line in p.stderr.splitlines():
                if line.startswith(("DIAG", "fatal")): seen[re.sub(r"port \d+", "port", line)] += 1
            if not good and counts["shown"] < 5:
                counts["shown"] += 1
                print("=== bad", p.returncode, p.stdout[-500:], p.stderr[-1500:], flush=True)
ws = [threading.Thread(target=work) for _ in range(together)]
[w.start() for w in ws]; [w.join() for w in ws]
print("RESULT", "at once", together, dict(counts), flush=True)
for line, n in seen.most_common(40): print("SEEN", n, line, flush=True)
