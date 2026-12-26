import os, platform, re, statistics, subprocess, sys, time
work, translator, rt, *sources = sys.argv[1:]
arch = 'arm64' if platform.machine() in ('arm64', 'aarch64') else 'amd64'
ALIGN = '-x86-experimental-pref-innermost-loop-alignment=6' if arch == 'amd64' else ''
WAYS = ['none', 'cold'] + (['aligned', 'both'] if ALIGN else [])
PADS = {'speed': (0, 16, 32, 48), 'nils': (0, 16, 32, 48), 'gofmt': (0,)}
def sh(c):
    r = subprocess.run(c, shell=True, capture_output=True, text=True)
    if r.returncode: print(c, r.stdout[-500:], r.stderr[-1500:]); sys.exit(1)
    return r.stdout
def pad(n): return '\ncore::arch::global_asm!(".pushsection .text.unlikely.a_pad,\\"axR\\",@progbits", ".p2align 6", ".skip %d", ".popsection");\n' % (64 + n)
sh(f'cp -r {rt} {work}/rt-cold')
mem = open(f'{work}/rt-cold/src/mem.rs').read()
old = "    #[inline]\n    pub fn is_nil(&self) -> bool {\n        self.p.is_null()\n    }\n"
assert mem.count(old) == 1
open(f'{work}/rt-cold/src/mem.rs', 'w').write(mem.replace(old, """    #[inline(always)]
    pub fn is_nil(&self) -> bool {
        if self.p.is_null() {
            std::hint::cold_path();
            true
        } else {
            false
        }
    }
"""))
for source in sources:
    name = os.path.basename(source.rstrip('/'))
    name = 'speed' if name == 'program' else name
    for way in WAYS:
        out = f'{work}/{name}-{way}.d'
        runtime = f'{work}/rt-cold' if way in ('cold', 'both') else rt
        sh(f'mkdir -p {out} && {translator} -runtime {runtime} -cache {work}/cache-{way} -targets linux/{arch} {source} {out}/{name}')
        config = f'{out}/{name}/.cargo/config.toml'
        text = open(config).read()
        if way in ('aligned', 'both'): open(config, 'w').write(text.replace('rustflags = [', f'rustflags = [\n    "-Cllvm-args={ALIGN}",'))
        main = f'{out}/{name}/main_go.rs'; text = open(main).read() if len(PADS[name]) > 1 else ''
        for n in PADS[name]:
            if text: open(main, 'w').write(text + pad(n))
            start = time.perf_counter()
            sh(f'cd {out}/{name} && cargo build -q --release --target-dir {work}/t-{name}-{way}')
            if not n: print(f'BUILD {name} {way} {time.perf_counter() - start:.0f} s, {os.path.getsize(f"{work}/t-{name}-{way}/release/{name}")} bytes', flush=True)
            sh(f'cp {work}/t-{name}-{way}/release/{name} {work}/{name}-{way}-{n}')
        sh(f'rm -r {work}/t-{name}-{way}')
def compare(name, case, arguments, rounds):
    programs = [f'{work}/go-{name}'] + [f'{work}/{name}-{w}-{n}' for w in WAYS for n in PADS[name]]
    times = {p: [] for p in programs}
    for _ in range(rounds):
        for p in programs:
            s = time.perf_counter(); subprocess.run([p, *arguments], check=True, capture_output=True); times[p].append((time.perf_counter() - s) * 1000)
    t = {p: statistics.median(v) for p, v in times.items()}; go = t[programs[0]]
    print(f'RESULT {case:36} Go {go:7.1f} ms ' + ' | '.join(w + ' ' + ' '.join(f'{t[f"{work}/{name}-{w}-{n}"] / go:.2f}' for n in PADS[name]) for w in WAYS), flush=True)
for source in sources:
    text = open(f'{source}/main.go').read() if os.path.exists(f'{source}/main.go') else ''
    if source.endswith('program'): [compare('speed', c, [c], 9) for c in re.findall(r'\n\t\t\{"([^"]+)", func\(\)', text)]
    if source.endswith('nils'): [compare('nils', c, [c], 9) for c in re.findall(r'\n\t\{"([^"]+)", func\(\)', text)]
    if source.endswith('gofmt'):
        goroot = sh('go env GOROOT').strip()
        compare('gofmt', 'gofmt', ['-l', *sh(f'find {goroot}/src/net {goroot}/src/go -name "*.go" -not -path "*/testdata/*"').split()], 9)
