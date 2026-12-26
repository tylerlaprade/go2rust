import os, platform, re, statistics, subprocess, sys, time
work, translator, rt, program, gofmt = sys.argv[1:]
arch = 'arm64' if platform.machine() in ('arm64', 'aarch64') else 'amd64'
FLAGS = {'none': '', 'inner64': '-x86-experimental-pref-innermost-loop-alignment=6', 'loops32': '-align-loops=32', 'loops64': '-align-loops=64'}
if arch == 'arm64': del FLAGS['inner64']
def sh(c):
    r = subprocess.run(c, shell=True, capture_output=True, text=True)
    if r.returncode: print(c, r.stdout[-500:], r.stderr[-1500:]); sys.exit(1)
    return r.stdout
def pad(n): return '\ncore::arch::global_asm!(".pushsection .text.unlikely.a_pad,\\"axR\\",@progbits", ".p2align 6", ".skip %d", ".popsection");\n' % (64 + n)
for name, source in (('speed', program), ('gofmt', gofmt)):
    sh(f'{translator} -runtime {rt} -cache {work}/cache -targets linux/{arch} {source} {work}/{name}')
main = f'{work}/speed/main_go.rs'; text = open(main).read()
for name in ('speed', 'gofmt'):
    config = open(f'{work}/{name}/.cargo/config.toml').read()
    for flag, value in FLAGS.items():
        open(f'{work}/{name}/.cargo/config.toml', 'w').write(config.replace('rustflags = [', f'rustflags = [\n    "-Cllvm-args={value}",') if value else config)
        for n in ((0, 16, 32, 48) if name == 'speed' else (0,)):
            if name == 'speed': open(main, 'w').write(text + pad(n))
            start = time.perf_counter()
            sh(f'cd {work}/{name} && cargo build -q --release --target-dir {work}/t-{name}-{flag}')
            if not n: print(f'BUILD {name} {flag} {time.perf_counter() - start:.0f} s, {os.path.getsize(f"{work}/t-{name}-{flag}/release/{name}")} bytes')
            sh(f'cp {work}/t-{name}-{flag}/release/{name} {work}/{name}-{flag}-{n}')
cases = re.findall(r'\n\t\t\{"([^"]+)", func\(\)', open(f'{program}/main.go').read())
sets = {c: [f'{work}/go-speed'] + [f'{work}/speed-{f}-{n}' for f in FLAGS for n in (0, 16, 32, 48)] for c in cases}
def took(command, rounds):
    times = {c[0]: [] for c in command}
    for _ in range(rounds):
        for c in command:
            s = time.perf_counter(); subprocess.run(c, check=True, capture_output=True); times[c[0]].append((time.perf_counter() - s) * 1000)
    return {k: statistics.median(v) for k, v in times.items()}
for case, programs in sets.items():
    t = took([(p, case) for p in programs], 9); go = t[programs[0]]
    print(f'RESULT {case:36} Go {go:7.1f} ms ' + ' | '.join(f + ' ' + ' '.join(f'{t[f"{work}/speed-{f}-{n}"] / go:.2f}' for n in (0, 16, 32, 48)) for f in FLAGS))
goroot = sh('go env GOROOT').strip()
files = sh(f'find {goroot}/src/net {goroot}/src/go -name "*.go" -not -path "*/testdata/*"').split()
t = took([(f'{work}/go-gofmt', '-l', *files)] + [(f'{work}/gofmt-{f}-0', '-l', *files) for f in FLAGS], 9); go = t[f'{work}/go-gofmt']
print(f'RESULT gofmt Go {go:.0f} ms ' + ' | '.join(f'{f} {t[f"{work}/gofmt-{f}-0"] / go:.2f}' for f in FLAGS))
