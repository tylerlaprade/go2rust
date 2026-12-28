import ctypes
import subprocess
import sys
import threading
import time


def used(process):
    if sys.platform == "darwin":
        info = (ctypes.c_uint64 * 40)()
        ctypes.CDLL("/usr/lib/libproc.dylib").proc_pid_rusage(process.pid, 2, info)
        return info[8], info[9]
    if sys.platform == "linux":
        lines = dict(line.split(":", 1) for line in open(f"/proc/{process.pid}/status") if ":" in line)
        resident = int(lines["VmRSS"].split()[0]) * 1024
        return resident, resident
    counters = (ctypes.c_size_t * 10)()
    counters[0] = 72
    kernel = ctypes.WinDLL("kernel32")
    kernel.K32GetProcessMemoryInfo(ctypes.c_void_p(int(process._handle)), counters, 72)
    return counters[2], counters[7]


def follow(name, program, case, results):
    process = subprocess.Popen([program, case], stdout=subprocess.PIPE, text=True)
    row = []
    for line in process.stdout:
        if line.startswith("PEAK"):
            time.sleep(0.3)
            row.append(("peak", used(process)))
        if line.startswith("REST"):
            begin = time.time()
            for after in (0.2, 3, 60, 135):
                time.sleep(max(0, begin + after - time.time()))
                row.append((f"{after} s after", used(process)))
            process.kill()
    results[name, case] = row


results = {}
threads = []
for case in ("quiet", "busy"):
    for pair in sys.argv[1:]:
        name, program = pair.split("=")
        threads.append(threading.Thread(target=follow, args=(name, program, case, results)))
for t in threads:
    t.start()
for t in threads:
    t.join()
for (name, case), row in results.items():
    print("MEM", f"{case:6}{name:7}", "  ".join(f"{what}: {a / 1e6:.0f}/{b / 1e6:.0f}" for what, (a, b) in row), "MB resident/charged")
