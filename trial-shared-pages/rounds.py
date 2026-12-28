import collections, re, subprocess, sys, time
work, names = sys.argv[1], sys.argv[2:]
failed, rounds, odd, shown = (collections.Counter() for _ in range(4))
end = time.time() + 45 * 60
while time.time() < end and (not rounds or min(rounds[n] for n in names) < 3000):
    for name in names:
        try:
            r = subprocess.run([f"{work}/run-{name}", "50"], capture_output=True, text=True, timeout=240)
        except subprocess.TimeoutExpired:
            odd[name] += 1
            print(name, "ran over 240 s", flush=True)
            continue
        last = re.search(r"(\d+) of (\d+) rounds failed", r.stdout)
        if last:
            failed[name] += int(last[1])
            rounds[name] += int(last[2])
        if (not last or int(last[1]) or r.returncode) and shown[name] < 6:
            shown[name] += 1
            print(name, "status", r.returncode, (r.stdout + r.stderr)[:1200], flush=True)
        odd[name] += last is None
for name in names:
    print(f"RESULT {name}: {failed[name]} of {rounds[name]} rounds failed, {odd[name]} runs ended early")
