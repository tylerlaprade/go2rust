import os, resource, subprocess, sys
exes = dict(a.split('=', 1) for a in sys.argv[1:])
def cpu(exe, case):
    a = resource.getrusage(resource.RUSAGE_CHILDREN)
    subprocess.run([exe, case], stdout=subprocess.DEVNULL, check=True)
    b = resource.getrusage(resource.RUSAGE_CHILDREN)
    return b.ru_utime - a.ru_utime
for case in ['deferred call', 'recovered panic', 'recovered panic beneath many calls']:
    t = {k: [] for k in exes}
    for _ in range(15):
        for k, e in exes.items():
            t[k].append(cpu(e, case))
    print('RESULT', case, {k: f'{min(v)*1000:.0f}/{sorted(v)[7]*1000:.0f} ms' for k, v in t.items()})
