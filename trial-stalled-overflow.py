import os, random, re, resource, select, subprocess, sys, time

os.chdir(sys.argv[1])
began = time.time()
NAMES = ["batch", "master", "shared", "separate"]
KEPT = {"free": "Pages free", "compressed": "Pages stored in compressor", "in": "Compressions", "out": "Decompressions", "swapped": "Swapouts"}
QUIET_UNTIL, FULL_UNTIL = 3300, 4800


def deepest(program):
    child = subprocess.Popen([program, "alone"], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
    last = ""
    for line in child.stdout:
        last = line.strip()
    child.wait()
    return last


def memory():
    said = subprocess.run(["vm_stat"], capture_output=True, text=True).stdout
    return {k: int(re.search(name + r"\D*:\s+(\d+)", said)[1]) >> 8 for k, name in KEPT.items()}


def translated(version):
    child = subprocess.Popen([f"./{version}-release", "together", depths[version]], stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    at = time.time()
    ready = select.select([child.stdout], [], [], 180)[0]
    lasted = time.time() - at
    child.kill()
    child.wait()
    child.stdout.close()
    child.stderr.close()
    return lasted, "met" if ready else "NOT-MET"


def plain(how):
    at = time.time()
    said = subprocess.run(["./touch", how], capture_output=True, text=True, timeout=180)
    return time.time() - at, said.stdout.strip() or f"FAILED {said.returncode}"


depths = {v: deepest(f"./{v}-release") for v in ("batch", "master")}
print("DEPTHS", depths, flush=True)
ballast = None
condition = "quiet"
turn = 0
while time.time() - began < FULL_UNTIL:
    if ballast is None and time.time() - began > QUIET_UNTIL:
        condition = "full"
        total = int(subprocess.run(["sysctl", "-n", "hw.memsize"], capture_output=True, text=True).stdout) >> 20
        code = "import os,sys,time\nkept=[os.urandom(1<<20) for _ in range(int(sys.argv[1]))]\nprint('held',flush=True)\nwhile True: time.sleep(9)"
        ballast = subprocess.Popen([sys.executable, "-c", code, str(max(total - 5120, 1024))], stdout=subprocess.PIPE)
        ballast.stdout.readline()
        print("BALLAST", max(total - 5120, 1024), memory(), flush=True)
    for name in random.sample(NAMES, len(NAMES)):
        before, used = memory(), resource.getrusage(resource.RUSAGE_CHILDREN)
        lasted, said = translated(name) if name in depths else plain(name)
        after, now = memory(), resource.getrusage(resource.RUSAGE_CHILDREN)
        print(f"ROW {condition} {turn} {name} {lasted:.2f} system={now.ru_stime - used.ru_stime:.2f} faults={now.ru_minflt - used.ru_minflt} major={now.ru_majflt - used.ru_majflt} free={before['free']}>{after['free']} compressed={before['compressed']}>{after['compressed']} compressions={after['in'] - before['in']} decompressions={after['out'] - before['out']} swapouts={after['swapped'] - before['swapped']} {said if lasted > 3 or not said[0].isdigit() else ''}", flush=True)
    turn += 1
ballast.kill()
