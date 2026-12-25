import os
import signal
import subprocess
import tempfile
import time
from collections import Counter
from pathlib import Path

work = Path(os.environ.get("TMPDIR") or tempfile.gettempdir()) / "go2rust-rules-fixtures"
profile = os.environ["RULES_PROFILE"]
for name in ["several_goroutines_start_programs", "deadlock_is_reported_once", "programs_start_under_load"]:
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
    counts, slowest = Counter(), 0.0
    for _ in range(25):
        start = time.time()
        p = subprocess.Popen(
            [exe], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL, start_new_session=True
        )
        try:
            got, _ = p.communicate(timeout=30)
            slowest = max(slowest, time.time() - start)
            counts["right" if got == want else "WRONG"] += 1
        except subprocess.TimeoutExpired:
            counts["hung"] += 1
            os.killpg(p.pid, signal.SIGKILL)
            p.communicate()
    print(name, profile, dict(counts), f"slowest {slowest:.1f} s", flush=True)
