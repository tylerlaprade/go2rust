import subprocess
import sys

for side in sys.argv[1:]:
    hung = 0
    for turn in range(10):
        run = subprocess.Popen([f"../{side}-random.exe"], stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        try:
            out, err = run.communicate(timeout=15)
            status = hex(run.returncode)
        except subprocess.TimeoutExpired:
            run.kill()
            out, err = run.communicate()
            status = "hung"
            hung += 1
        told = [line for line in err.decode(errors="replace").splitlines() if line.startswith("TELL")]
        if turn < 2:
            print(f"FIX {side} turn {turn} {status}, {len(out.splitlines())} lines", flush=True)
            for line in told[:70]:
                print("FIX  ", line)
    print(f"FIX {side}: {hung} of 10 hung", flush=True)
