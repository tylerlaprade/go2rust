import subprocess, sys, time, threading, os, signal
exe, temp = sys.argv[1:3]

def run(told, done, sample_after=8, limit=90):
    start = time.time()
    p = subprocess.Popen([exe, told, done], stdout=subprocess.PIPE, stderr=open(temp + "/err.txt", "wb"))
    sampled = ""
    while p.poll() is None and time.time() - start < limit:
        time.sleep(0.02)
        if not sampled and time.time() - start > sample_after:
            sampled = subprocess.run(["sample", str(p.pid), "2", "-mayDie"], capture_output=True, text=True, errors="replace").stdout or "none"
    late = p.poll() is None
    if late:
        p.kill()
    p.wait()
    size = os.path.getsize(temp + "/err.txt")
    first = open(temp + "/err.txt", "rb").readline().decode(errors="replace").strip()
    print("RESULT %-24s %6.2f s exit %s report %d bytes %s %s" % (told, time.time() - start, p.returncode, size, first[:60], "KILLED" if late else ""), flush=True)
    return sampled

shown = 0
def tell(s):
    global shown
    if s and shown < 3:
        shown += 1
        print("SAMPLE\n" + "\n".join(s.splitlines()[:140]), flush=True)

for told in ["nothing", "notify", "notify all", "ignore", "nothing", "notify"]:
    tell(run(told, "overflow"))
for i in range(25):
    tell(run("notify", "overflow"))
for i in range(5):
    tell(run("nothing", "overflow"))
print("four at once", flush=True)
for i in range(6):
    all = [threading.Thread(target=lambda t=t: subprocess.run([exe, t, "overflow"], capture_output=True)) for t in ["nothing", "notify all", "ignore"]]
    [t.start() for t in all]
    tell(run("notify", "overflow"))
    [t.join() for t in all]
