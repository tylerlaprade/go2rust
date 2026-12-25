import ctypes
import os
import re
import signal
import subprocess
import sys
import tempfile
import threading
import time
from collections import Counter
from pathlib import Path

SECONDS = int(os.environ.get("SECONDS_EACH", "4800"))
HUNG = int(os.environ.get("HUNG", "150"))
TOGETHER = 2
ENOUGH = 3
work = Path(os.environ.get("TMPDIR") or tempfile.gettempdir()) / "go2rust-rules-fixtures"
lock = threading.Lock()
counts: Counter[str] = Counter()
slowest = 0.0


class Place(ctypes.Structure):
    _fields_ = [
        ("file", ctypes.c_char_p),
        ("base", ctypes.c_void_p),
        ("name", ctypes.c_char_p),
        ("address", ctypes.c_void_p),
    ]


def said(command: list[str]) -> str:
    try:
        return subprocess.run(
            command, capture_output=True, text=True, errors="replace", timeout=120, check=False
        ).stdout
    except subprocess.TimeoutExpired:
        return ""


def system_name(address: str) -> str:
    place = Place()
    if ctypes.CDLL(None).dladdr(ctypes.c_void_p(int(address, 16)), ctypes.byref(place)):
        return f"{(place.name or b'?').decode()} in {(place.file or b'?').decode()}"
    return address


def children(pid: int) -> list[int]:
    direct = [int(kid) for kid in said(["pgrep", "-P", str(pid)]).split()]
    return direct + [grand for kid in direct for grand in children(kid)]


def show_stacks(exe: Path, stacks: Path, pids: list[int]) -> None:
    for pid in pids:
        os.kill(pid, signal.SIGEMT)
    time.sleep(5)
    print(said(["ps", "-o", "pid,ppid,stat,etime,command", "-p", ",".join(map(str, pids))]))
    threads: dict[tuple[str, str], list[str]] = {}
    process = base = ""
    for key, value in re.findall(r"^(\S+) (0x\w+)$", stacks.read_text(), re.MULTILINE):
        if key == "process":
            process = str(int(value, 16))
        elif key == "program":
            base = value
        else:
            threads.setdefault((process, f"{base} {key}"), []).append(value)
    for (pid, where), addresses in threads.items():
        base = where.split()[0]
        names = said(["atos", "-o", str(exe), "-l", base, *addresses]).splitlines()
        print(f"  process {pid} thread {where.split()[1]}")
        for address, name in zip(addresses, names, strict=False):
            print("     ", (system_name(address) if name.startswith("0x") else name)[:200])
    sys.stdout.flush()


def once(exe: Path, want: bytes, number: str) -> None:
    global slowest
    stacks = work / f"stacks-{number}"
    stacks.unlink(missing_ok=True)
    start = time.time()
    p = subprocess.Popen(
        [exe],
        stdin=subprocess.DEVNULL,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        start_new_session=True,
        env=os.environ
        | {"DYLD_INSERT_LIBRARIES": str(work / "stacks.dylib"), "STACKS_OUT": str(stacks)},
    )
    try:
        got, _ = p.communicate(timeout=HUNG)
        with lock:
            slowest = max(slowest, time.time() - start)
            counts["right" if got == want else "WRONG"] += 1
            if got != want:
                print("WRONG, exit", p.returncode, got[:20000].decode(errors="replace"), flush=True)
    except subprocess.TimeoutExpired:
        kids = children(p.pid)
        with lock:
            counts["hung"] += 1
            print("HUNG", p.pid, "children", kids, flush=True)
            show_stacks(exe, stacks, [*kids, p.pid])
        for kid in kids:
            os.kill(kid, signal.SIGKILL)
        os.killpg(p.pid, signal.SIGKILL)
        p.communicate()


def repeat(exe: Path, want: bytes, worker: int, until: float) -> None:
    while time.time() < until and counts["WRONG"] + counts["hung"] < ENOUGH:
        once(exe, want, str(worker))


def main() -> int:
    source = Path(__file__).with_name("stacks.c")
    work.mkdir(parents=True, exist_ok=True)
    subprocess.run(["cc", "-dynamiclib", "-o", work / "stacks.dylib", source], check=True)
    if len(sys.argv) > 1:
        exe, want = Path(sys.argv[1]), Path(sys.argv[2]).read_bytes()
    else:
        name, profile = os.environ["NAMES"], os.environ["RULES_PROFILE"]
        out, target = work / "out/XFAIL" / name, work / "target"
        subprocess.run(
            ["cargo", "build", "-q", "--profile", profile],
            cwd=out,
            env=os.environ | {"CARGO_TARGET_DIR": str(target)},
            check=True,
        )
        crate = (out / "Cargo.toml").read_text().split('name = "', 1)[1].split('"')[0]
        exe = target / ("debug" if profile == "dev" else profile) / crate
        want = (Path("tests/XFAIL") / name / "expected_output.txt").read_bytes()
    until = time.time() + SECONDS
    workers = [
        threading.Thread(target=repeat, args=(exe, want, worker, until))
        for worker in range(TOGETHER)
    ]
    for worker in workers:
        worker.start()
    for worker in workers:
        worker.join()
    print(exe.name, dict(counts), f"slowest {slowest:.1f} s", flush=True)
    return int(counts["WRONG"] + counts["hung"] > 0)


if __name__ == "__main__":
    sys.exit(main())
