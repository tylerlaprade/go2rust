import os
import re
import subprocess
import sys

go, dll, *ours = sys.argv[1:]
cases = "illegal_handled illegal_stepped_past illegal_unhandled write_handled write_continued write_unhandled".split()
if os.environ["PROCESSOR_ARCHITECTURE"] == "AMD64":
    cases += ["backward_leaf", "pushed_leaf"]


def run(program, *args):
    try:
        done = subprocess.run([program, os.path.abspath(dll), *args], capture_output=True, timeout=20)
    except subprocess.TimeoutExpired:
        return "still running after 20s", "", ""
    text = done.stderr.decode(errors="replace")
    first = next((line for line in text.splitlines() if line.startswith("Exception ")), "no Exception line" if text else "")
    frames = re.findall(r"^(?:created by )?(main\.[\w.]+)", text, flags=re.M)
    print("FIX     ", os.path.basename(program), *args, "frames:", *frames, "| lines from go2rust:", text.count("go2rust"))
    return hex(done.returncode), done.stdout.decode(errors="replace").strip(), re.sub(r"(?<!Exception )0x[0-9a-f]{8,}", "0x…", first)


different = 0
for case in cases:
    for where in ("main", "goroutine"):
        want = run(go, case, where)
        print("FIX go  ", case, where, *want)
        for program in ours:
            got = run(program, case, where)
            if got != want:
                different += 1
            print("FIX " + ("same" if got == want else "DIFFERENT"), program.replace("\\", "/").split("/")[-2], *(() if got == want else got))
sys.exit(different > 0)
