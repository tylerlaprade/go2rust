import subprocess, sys, os, signal, time
exe, n = sys.argv[1], int(sys.argv[2])
env = dict(os.environ)
if len(sys.argv) > 3: env["DYLD_INSERT_LIBRARIES"] = sys.argv[3]
c = {"ok": 0, "hung": 0, "failed": 0}; ts = []; notes = []
for _ in range(n):
    a = time.time()
    p = subprocess.Popen([exe], stdout=subprocess.PIPE, stderr=subprocess.PIPE, start_new_session=True, env=env)
    try:
        out, err = p.communicate(timeout=15)
        ok = p.returncode == 0 and out == b"done\n"
        c["ok" if ok else "failed"] += 1; ts.append(time.time() - a)
        if not ok: notes.append((p.returncode, err[:200]))
    except subprocess.TimeoutExpired:
        c["hung"] += 1
        os.killpg(p.pid, signal.SIGKILL); p.communicate()
print(os.path.relpath(exe), "with the calls" if len(sys.argv) > 3 else "as is", c, "slowest finish %.1fs" % max(ts or [0]), notes[:2])
