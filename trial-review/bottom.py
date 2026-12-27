import collections, subprocess, sys
program = sys.argv[1]
def run(n):
    try:
        p = subprocess.run([program, str(n)], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=60)
    except subprocess.TimeoutExpired:
        return "hung", ""
    out = p.stdout.decode(errors="replace")
    if p.returncode == 0 and out == "fits\n":
        return "fits", out
    if p.returncode == 2 and "stack overflow" in out:
        return "overflow reported", out
    return "BROKEN status %d" % p.returncode, out
low, high = 1000, 40_000_000
print("shallow:", run(low)[0], "far too deep:", run(high)[0], flush=True)
while high - low > 1:
    middle = (low + high) // 2
    low, high = (middle, high) if run(middle)[0] == "fits" else (low, middle)
print("deepest that fits", low, flush=True)
for n in range(low - 3, low + 5):
    said = collections.Counter()
    for _ in range(12):
        what, out = run(n)
        said[what] += 1
        if what.startswith("BROKEN") and said[what] == 1:
            print("n - deepest", n - low, "printed", repr(out[:400]), flush=True)
    print("n - deepest", n - low, dict(said), flush=True)
