from __future__ import annotations

import os
import re
import shutil
import sys
from typing import TYPE_CHECKING

from rules_lines import CRASH, WHY, cargo, printed
from rules_order import REPO, build, prepare, run

if TYPE_CHECKING:
    from pathlib import Path

NAME = "changed"
STACK_LINE = re.compile(r"\b(main|other)\.go:(\d+)")
LOST = {"none from the changed file": "here", "none": "here|elsewhere"}


def lines_shown(want: str, trace: str, got: str, report: str) -> str:
    if CRASH not in report:
        return "the crash report lost Go's message"
    reasons = WHY.findall(report)
    if (got, STACK_LINE.findall(report)) == (want, STACK_LINE.findall(trace)):
        return "all" if reasons == [] else "all, but it says lines are missing"
    if len(reasons) != 1 or f"{NAME}/main_go.rs" not in reasons[0]:
        return "it doesn't say once which file changed"
    for shown, functions in LOST.items():
        kept = re.sub(
            rf"^({functions}) \d+ true$", r"\1 0 false", want, flags=re.MULTILINE
        )
        if got == kept and not STACK_LINE.search(report):
            return shown
    return "a wrong Go line"


class Program:
    def __init__(self) -> None:
        translator, self.work = prepare("go2rust-changed-rust")
        self.written = self.work / "rust" / NAME
        self.renamed = self.work / "rust" / "renamed"
        for old in (self.written, self.renamed):
            shutil.rmtree(old, ignore_errors=True)
        source = self.work / "go" / NAME
        source.mkdir(parents=True, exist_ok=True)
        testdata = REPO / "tools/testdata/changed"
        shutil.copy(testdata / "other.go", source)
        text = (testdata / "main.go").read_text(encoding="utf-8")
        truth, _ = build(NAME, text, translator, self.work)
        self.go = printed(truth)
        self.rust = {file.name: file.read_bytes() for file in self.written.glob("*.rs")}

    def restore(self) -> Path:
        if self.renamed.exists():
            self.renamed.rename(self.written)
        for name, text in self.rust.items():
            (self.written / name).write_bytes(text)
        return self.written

    def edit(self) -> Path:
        text = b"// A comment\n" + self.rust["main_go.rs"]
        (self.restore() / "main_go.rs").write_bytes(text)
        return self.written

    def reformat(self) -> Path:
        root = self.restore() / "main.rs"
        run(["rustfmt", "--edition=2021", "--config=tab_spaces=2", root], self.work)
        return self.written

    def rename(self) -> Path:
        self.restore().rename(self.renamed)
        return self.renamed

    def lines(self, folder: Path, profile: str) -> str:
        target = self.work / "changed-target"
        done = cargo(
            ["build", "--profile", profile], folder, CARGO_TARGET_DIR=str(target)
        )
        if done.returncode != 0:
            return "the build failed"
        suffix = ".exe" if os.name == "nt" else ""
        place = "debug" if profile == "dev" else profile
        ran = printed(target / place / f"{NAME}{suffix}")
        return lines_shown(self.go.stdout, self.go.stderr, ran.stdout, ran.stderr)


def main() -> int:
    program = Program()
    good = True
    for profile in ("dev", "release"):
        for way, change, expected in (
            ("untouched", program.restore, "all"),
            ("edited", program.edit, "none from the changed file"),
            ("with the edit undone", program.restore, "all"),
            ("formatted", program.reformat, "none"),
            ("renamed", program.rename, "all"),
        ):
            shown = program.lines(change(), profile)
            wrong = "" if shown == expected else f", WRONG: expected {expected}"
            print(f"{profile}, {way}: {shown}{wrong}", flush=True)
            good = good and shown == expected
    return int(not good)


if __name__ == "__main__":
    sys.exit(main())
