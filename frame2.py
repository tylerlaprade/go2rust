import re, subprocess, sys, time, statistics, os
work, translator, rt, program = sys.argv[1:]
def sh(c, **k): return subprocess.run(c, shell=True, capture_output=True, text=True, **k)
FLAGS = {5: '-x86-experimental-pref-innermost-loop-alignment=5', 6: '-x86-experimental-pref-innermost-loop-alignment=6', 7: '-align-loops=32'}
def built(mode, name, edit, align=0):
    d = f'{work}/{mode}'
    config = open(f'{d}.config').read()
    if align: config = config.replace('rustflags = [', f'rustflags = [\n    "-Cllvm-args={FLAGS[align]}",')
    open(f'{d}/.cargo/config.toml', 'w').write(config)
    main = open(f'{d}.main_go').read()
    n = main.index('pub fn stringBuilder('); end = main.index('\n}\n', n) + 3
    open(f'{d}/main_go.rs', 'w').write(main[:n] + edit(main[n:end]) + main[end:])
    r = sh(f'cd {d} && CARGO_PROFILE_RELEASE_STRIP=false cargo build -q --release --target-dir {work}/t-{align}{mode[-4:]}')
    if r.returncode: print(name, r.stderr[-1500:]); return
    sh(f'cp {work}/t-{align}{mode[-4:]}/release/{mode} {work}/{name}'); names.append(name)
def told(f):
    return f.replace('    let mut total: isize = 0isize;\n', '    let mut total: isize = 0isize;\n    let mut told = std::env::var_os("WHERE").is_none();\n', 1)
def where(f, at): return f.replace('            total = (total +', f'            if !told {{ told = true; let a = {at}; eprintln!("builder at mod 64 = {{}}, mod 4096 = {{}}", a % 64, a % 4096); }}\n            total = (total +', 1)
stack = lambda f: where(told(f), '(&raw const b) as usize')
heap = lambda f: where(told(f), 'b.addr()' if False else 'unsafe { std::mem::transmute_copy::<_, usize>(&b) }')
def register(f):
    f = f.replace('strings::Builder::zero()', 'strings::Builder::zero()')
    i = f.index('                let mut j: isize = 0isize;')
    f = f[:i] + '                let here = std::hint::black_box(addr!(mut b));\n' + f[i:]
    return stack(f.replace('WriteByte(addr!(mut b)', 'WriteByte(here'))
def shifted(n):
    def edit(f):
        inner = stack(f).replace('pub fn stringBuilder(', '#[inline(never)]\nfn inner_builder(', 1)
        return inner + f'''pub fn stringBuilder(rounds: isize, length: isize) -> isize {{
    let mut pad = [0u8; {n}];
    std::hint::black_box(&mut pad);
    let total = inner_builder(rounds, length);
    std::hint::black_box(&mut pad);
    total
}}
'''
    return edit
names = []
sh(f'cp -r {rt} {rt}-cold')
mem = open(f'{rt}-cold/src/mem.rs').read()
old = """    #[inline]
    pub fn is_nil(&self) -> bool {
        self.p.is_null()
    }
"""
assert old in mem
open(f'{rt}-cold/src/mem.rs', 'w').write(mem.replace(old, """    #[inline(always)]
    pub fn is_nil(&self) -> bool {
        if self.p.is_null() {
            std::hint::cold_path();
            true
        } else {
            false
        }
    }
"""))
MODES = ('heap', 'stack', 'heapcold', 'stackcold')
for mode in MODES:
    variables, runtime = mode.removesuffix('cold'), rt + ('-cold' if mode.endswith('cold') else '')
    r = sh(f'GO2RUST_ADDRESSED_VARIABLES={variables} {translator} -runtime {runtime} -cache {work}/cache-{mode} -targets linux/amd64 {program} {work}/{mode}')
    if r.returncode: print(r.stderr[-800:]); sys.exit(1)
    sh(f'cp {work}/{mode}/main_go.rs {work}/{mode}.main_go; cp {work}/{mode}/.cargo/config.toml {work}/{mode}.config')
def pad(n): return '\ncore::arch::global_asm!(".pushsection .text.unlikely.a_pad,\\"axR\\",@progbits", ".p2align 6", ".skip %d, 0x90", ".popsection");\n' % (64 + n)
same = lambda f: f
for align in (0, 6):
    for n in (0, 16, 32, 48):
        for mode in MODES: built(mode, f'{mode}-a{align}-{n}', lambda f: f + pad(n), align)
for n in names:
    ls = sh(f"objdump -d {work}/{n}").stdout.splitlines(); at = {}; inside = False; found = []
    for i, l in enumerate(ls):
        if l.endswith('>:'): inside = 'main_go' in l; continue
        m = re.match(r'\s*([0-9a-f]+):\t', l)
        if not m or not inside: continue
        here = int(m[1], 16); at[here] = i
        j = re.search(r'\tj[a-z]+\s+(?:0x)?([0-9a-f]+)', l)
        if j and 0 < here - int(j[1], 16) < 0x70 and int(j[1], 16) in at:
            body = ls[at[int(j[1], 16)]:i + 1]
            if any(re.search(r'mov\s+%[a-z0-9]+[lb],\(%r\w+,%r\w+', x) for x in body): found.append((int(j[1], 16), here, body))
    print('LOOP', n, [f'{a:x}: {a % 64}..{b % 64} of {b - a}' for a, b, _ in found], 'size', os.path.getsize(f'{work}/{n}'))
    if n.endswith('a0-0'):
        for _, _, body in found:
            for x in body: print('ASM', n, x)
names.insert(0, 'go-0'); took = {n: [] for n in names}
for _ in range(25):
    for n in names:
        s = time.perf_counter(); subprocess.run([f'{work}/{n}', 'strings.Builder'], check=True, capture_output=True); took[n].append((time.perf_counter() - s) * 1000)
go = statistics.median(took['go-0'])
for n in names:
    t = sorted(took[n]); print(f'RESULT {n:15} min {t[0]:6.1f} median {statistics.median(t):6.1f} high {t[-3]:6.1f} times Go {statistics.median(t) / go:.2f}')
