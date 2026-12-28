import os
import re
import subprocess
import sys
import time

work = sys.argv[1]
for who, runs, limit in [('go', 3, 200), ('after', 12, 200), ('before', 3, 90), ('go', 2, 200), ('after', 4, 200)]:
    for i in range(runs):
        t = time.time()
        with open('err.txt', 'wb') as err:
            p = subprocess.Popen([os.path.join(work, 'slow-' + who + '.exe')], stdout=subprocess.DEVNULL, stderr=err)
            try:
                end = p.wait(limit)
            except subprocess.TimeoutExpired:
                p.kill()
                p.wait()
                end = 'LIMIT'
        s = re.findall(r'STAMP (\d+) (.*) (\d+)', open('err.txt', errors='replace').read())
        parts, last = [], 0
        for ms, what, n in s:
            key = what + (n if n != '0' else '')
            if parts and parts[-1][0] == key:
                parts[-1][1] += int(ms) - last
                parts[-1][2] += 1
            else:
                parts.append([key, int(ms) - last, 1])
            last = int(ms)
        print(f"FIX {who} end={end} {time.time() - t:.1f}s", ' '.join(f'{k}:{v}ms/{c}' for k, v, c in parts), flush=True)
