from __future__ import annotations

import os
import re
import shutil
import sys
from typing import TYPE_CHECKING

from rules_lines import WARNING, cargo
from rules_order import REPO, prepare, printed, run

if TYPE_CHECKING:
    from pathlib import Path

NAME = "refactored"
TABLE = b"go_pc"
MODULE = "go_example_com__refactored"
FIRST = "pub fn init() {}\n\npub fn Add(a: isize, b: isize) -> isize {\n    a + b\n}\n"
SECOND = "pub fn init() {}\n\npub fn Double(n: isize) -> isize {\n    n * 2\n}\n"
SUM = f'eprintln!("{{}} {{}}", {MODULE}_first::Add(2, 3), {MODULE}_second::Double(4))'
RUNTIME_MAIN = f"fn main() {{\n    gort::run_main(|| {{}}, || {SUM})\n}}\n"
PLAIN_MAIN = f"fn main() {{\n    {SUM};\n}}\n"
EMPTY_MAIN = "fn main() {}\n"
RUNTIME_CRATE = re.compile(
    r'^(?!gort-positions)\w+ = \{ path = "[./]*vendor/go/.*\n', re.MULTILINE
)
LINKER = re.compile(
    r"^(?:build = |gort-positions = |\[profile.*gort-positions\]\nopt-level).*\n",
    re.MULTILINE,
)


def package(folder: Path, root: str, text: str) -> None:
    for file in [*folder.glob("*.rs"), *folder.glob("*.lines")]:
        file.unlink()
    (folder / root).write_text(text, encoding="utf-8")


def without(pattern: re.Pattern[str], folder: Path) -> None:
    for manifest in (folder, folder / "first", folder / "second"):
        path = manifest / "Cargo.toml"
        text = path.read_text(encoding="utf-8")
        path.write_text(pattern.sub("", text), encoding="utf-8")


def without_vendor(folder: Path) -> None:
    without(LINKER, folder)
    shutil.rmtree(folder / "vendor")


def problems(
    folder: Path, profile: str, want: str, *, runtime: bool, warned: bool
) -> str:
    done = cargo(
        ["build", "--profile", profile], folder, CARGO_TARGET_DIR=str(folder / "target")
    )
    if done.returncode != 0:
        return "the build failed"
    release = profile == "release"
    suffix = ".exe" if os.name == "nt" else ""
    exe = folder / "target" / ("release" if release else "debug") / f"{NAME}{suffix}"
    ran = printed(exe)
    found = []
    if (ran.returncode, ran.stdout, ran.stderr) != (0, "", want):
        found.append(
            f"it ended with status {ran.returncode} and printed {ran.stderr!r}"
        )
    if len(WARNING.findall(done.stderr)) != int(release and warned):
        found.append("the build's warning about Go lines is wrong")
    if release and (TABLE in exe.read_bytes()) != runtime:
        found.append("the table of Go lines is wrong")
    return "; ".join(found)


def main() -> int:
    translator, work = prepare("go2rust-refactored-rust")
    source, folder = REPO / "tools/testdata/refactored", work / NAME
    shutil.rmtree(folder, ignore_errors=True)
    run([translator, source, folder], REPO)
    go = work / f"{NAME}-go{'.exe' if os.name == 'nt' else ''}"
    run(["go", "build", "-o", go, "."], source)
    sums = printed(go).stderr
    steps = (
        ("as translated", lambda: None, sums, True, False),
        (
            "one package without the runtime",
            lambda: package(folder / "first", "lib.rs", FIRST),
            sums,
            True,
            False,
        ),
        (
            "two packages without the runtime",
            lambda: package(folder / "second", "lib.rs", SECOND),
            sums,
            True,
            False,
        ),
        (
            "only the runtime's main",
            lambda: package(folder, "main.rs", RUNTIME_MAIN),
            sums,
            True,
            True,
        ),
        (
            "nothing from the runtime",
            lambda: package(folder, "main.rs", PLAIN_MAIN),
            sums,
            False,
            False,
        ),
        (
            "an empty main",
            lambda: package(folder, "main.rs", EMPTY_MAIN),
            "",
            False,
            False,
        ),
        (
            "no runtime in Cargo.toml",
            lambda: without(RUNTIME_CRATE, folder),
            "",
            False,
            False,
        ),
        (
            "no linker step in Cargo.toml",
            lambda: without_vendor(folder),
            "",
            False,
            False,
        ),
    )
    good = True
    for way, change, want, runtime, warned in steps:
        change()
        for profile in ("dev", "release"):
            wrong = problems(folder, profile, want, runtime=runtime, warned=warned)
            print(f"{way}, {profile}: {wrong or 'right'}", flush=True)
            good = good and not wrong
    return int(not good)


if __name__ == "__main__":
    sys.exit(main())
