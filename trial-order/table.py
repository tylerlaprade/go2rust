import collections
import sys

t = collections.defaultdict(list)
order, names = [], []
for line in open(sys.argv[1]):
    who, what, v = line.split()
    t[who, what].append(float(v))
    if what not in order:
        order.append(what)
    if who not in names:
        names.append(who)
print(f"FIX {'us, least (median)':18}" + "".join(f"{n:>26}" for n in names))
for w in order:
    print(f"FIX {w:18}" + "".join(f"{min(t[n, w]):14.2f} ({sorted(t[n, w])[len(t[n, w]) // 2]:.2f})".rjust(26) for n in names))
