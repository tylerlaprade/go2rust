import os
import signal
import subprocess
import sys
import tempfile
import time
from collections import Counter
from pathlib import Path

RUNS = int(os.environ.get("RUNS", "25"))
work = Path(os.environ.get("TMPDIR") or tempfile.gettempdir()) / "go2rust-rules-fixtures"
profile = os.environ["RULES_PROFILE"]


def said(command: list[str], seconds: int = 60) -> str:
    try:
        done = subprocess.run(
            command, capture_output=True, text=True, errors="replace", timeout=seconds, check=False
        )
    except subprocess.TimeoutExpired:
        return f"{command[0]} took more than {seconds} s"
    return done.stdout + done.stderr


def describe(pid: int) -> None:
    kids = said(["pgrep", "-P", str(pid)]).split()
    print("  children:", kids, flush=True)
    for each in [*kids, str(pid)]:
        print(said(["ps", "-o", "pid,ppid,stat,etime,command", "-p", each]), flush=True)
        if sys.platform == "darwin":
            report = said(["sudo", "sample", each, "1", "-mayDie"])
            start = report.find("Call graph")
            print(report[start if start >= 0 else 0 :][:9000], flush=True)


bad = False
for name in os.environ["NAMES"].split():
    out = work / "out/XFAIL" / name
    target = work / "target"
    subprocess.run(
        ["cargo", "build", "-q", "--profile", profile],
        cwd=out,
        env=os.environ | {"CARGO_TARGET_DIR": str(target)},
        check=True,
    )
    crate = (out / "Cargo.toml").read_text().split('name = "', 1)[1].split('"')[0]
    exe = target / ("debug" if profile == "dev" else profile) / crate
    want = (Path("tests/XFAIL") / name / "expected_output.txt").read_bytes()
    counts, slowest, described = Counter(), 0.0, 0
    for _ in range(RUNS):
        start = time.time()
        p = subprocess.Popen(
            [exe],
            stdin=subprocess.DEVNULL,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            start_new_session=True,
        )
        try:
            got, _ = p.communicate(timeout=60)
            slowest = max(slowest, time.time() - start)
            counts["right" if got == want else "WRONG"] += 1
            if got != want:
                print("  WRONG, exit", p.returncode, got[:3000].decode(errors="replace"), flush=True)
        except subprocess.TimeoutExpired:
            counts["hung"] += 1
            if described < 3:
                described += 1
                describe(p.pid)
            for kid in said(["pgrep", "-P", str(p.pid)]).split():
                os.kill(int(kid), signal.SIGKILL)
            os.killpg(p.pid, signal.SIGKILL)
            p.communicate()
    print(name, profile, dict(counts), f"slowest {slowest:.1f} s", flush=True)
    bad = bad or counts["right"] != RUNS
sys.exit(bad)
