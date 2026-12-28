import os
import statistics
import subprocess
import sys
import threading
import time

here = os.path.dirname(os.path.abspath(__file__))
work = sys.argv[1]
bins = work + '/bin/'
os.makedirs(bins, exist_ok=True)
CAP = 3 << 30
progs = sorted(os.listdir(here + '/cost'))


def sh(cmd, cwd, **env):
    r = subprocess.run(cmd, cwd=cwd, env=dict(os.environ, **env), capture_output=True, text=True)
    if r.returncode:
        print('FIX failed', cmd[:3], cwd[-60:], (r.stdout + r.stderr)[-700:].replace('\n', '\nFIX '), flush=True)
    return r.returncode == 0


have = {}
for p in progs:
    src = here + '/cost/' + p
    have[p] = []
    if sh(['go', 'build', '-o', bins + p + '.go', '.'], src, GOTOOLCHAIN='go1.24.13'):
        have[p].append('go')
    for v, tool, rt, chain in (
        ('counted', work + '/old-tool', work + '/old/rt', 'go1.24.13'),
        ('today', work + '/new-tool', work + '/today/rt', 'local'),
    ):
        out = f'{work}/out-{v}/{p}'
        os.makedirs(os.path.dirname(out), exist_ok=True)
        if not sh([tool, '-runtime', rt, '-cache', f'{work}/cache-{v}', src, out], src, GOTOOLCHAIN=chain):
            continue
        if not sh(['cargo', 'build', '-q', '--release'], out, CARGO_TARGET_DIR=f'{work}/target-{v}', CARGO_INCREMENTAL='0'):
            continue
        os.replace(f'{work}/target-{v}/release/{p}', bins + p + '.' + v)
        have[p].append(v)
    if 'today' in have[p]:
        have[p].append('never')
    if os.path.exists(f'{here}/hand/src/bin/{p}.rs') and sh(
        ['cargo', 'build', '-q', '--release', '--bin', p], here + '/hand', CARGO_TARGET_DIR=work + '/target-hand'
    ):
        os.replace(f'{work}/target-hand/release/{p}', bins + p + '.hand')
        have[p].append('hand')


def run(p, v, n):
    env = dict(os.environ)
    if v == 'never':
        env['GOGC'] = 'off'
    start = time.perf_counter()
    program = bins + p + '.' + ('today' if v == 'never' else v)
    q = subprocess.Popen([program, str(n)], env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    over = []

    def watch():
        while q.returncode is None:
            try:
                rss = int(open(f'/proc/{q.pid}/statm').read().split()[1]) * 4096
            except (OSError, IndexError, ValueError):
                return
            if rss > CAP or time.perf_counter() - start > 60:
                over.append(rss)
                q.kill()
                return
            time.sleep(0.01)

    t = threading.Thread(target=watch)
    t.start()
    text = q.stdout.read()
    _, status, use = os.wait4(q.pid, 0)
    q.returncode = status
    took = time.perf_counter() - start
    t.join()
    return took, use.ru_maxrss / 1024, text.decode(errors='replace').strip()[-200:], status, bool(over)


for p in progs:
    if 'go' not in have[p]:
        continue
    n = 64
    while run(p, 'go', n)[0] < 0.4 and n < 1 << 24:
        n *= 2
    want = run(p, 'go', n)[2]
    print(f'FIX == {p} n={n}', flush=True)
    rows = {v: [] for v in have[p]}
    for _ in range(5):
        for v in rows:
            if rows[v] and rows[v][-1][4]:
                continue
            rows[v].append(run(p, v, n))
    for v, rs in rows.items():
        half = run(p, v, n // 2)
        peak = statistics.median(r[1] for r in rs)
        t = [r[0] for r in rs]
        grew = (peak - half[1]) * 1048576 / (n / 2)
        if any(r[4] for r in rs):
            verdict = 'STOPPED at the limit'
        elif all(r[2] == want and r[3] == 0 for r in rs):
            verdict = 'same'
        else:
            verdict = 'DIFFERENT ' + repr(rs[0][2:4])
        print(
            f'FIX   {v:8} {min(t) * 1000:8.0f} ms ({statistics.median(t) * 1000:.0f})  peak {peak:7.1f} MB'
            f'  half {half[1]:7.1f} MB  grows {grew:9.1f} B/round  {verdict}',
            flush=True,
        )
