from __future__ import annotations

import os
import re
import subprocess
import sys
import tempfile
from collections import defaultdict
from pathlib import Path

from skipped_drops import Drop, known

REPO = Path(__file__).resolve().parent.parent
KNOWN = REPO / "tools/skipped_drops/windows.tsv"
LINUX = "x86_64-unknown-linux-gnu"
WINDOWS = ("x86_64-pc-windows-msvc", "aarch64-pc-windows-msvc")
MIR_OF_THE_LIBRARY = ("cargo", "+nightly", "rustc", "-q", "--lib")
FULL_NAMES = ("-Awarnings", "-Ztrim-diagnostic-paths=no")

ITEM = re.compile(r"^(?=\S)", re.MULTILINE)
NAME = re.compile(r"fn (.*?)\((?=_1: |\) ->)")
PARAMETER = re.compile(r"(_\d+): (.*?)(?=, _\d+: |\) -> )")
LOCAL = re.compile(r"^\s+let (?:mut )?(_\d+): (.*);$", re.MULTILINE)
BLOCK = re.compile(
    r"^    (bb\d+)(?: \(cleanup\))?: \{\n(.*?)^    \}", re.MULTILINE | re.DOTALL
)
NEXT = re.compile(r"\bbb\d+\b")
DROP = re.compile(r"^\s+drop\(\D*(_\d+).*\) -> ", re.MULTILINE)
CALL = re.compile(
    r"^\s+(?:\S+|\(.*?\)) = (.*?)\((?:copy |move |const |\)).* -> .*unwind: (bb\d+)",
    re.MULTILINE,
)
PLACE = re.compile(r":\d+:\d+: \d+:\d+")
OF_RUST = re.compile(r"<?&?(?:mut )?(?:std|core|alloc)::(?!.*\{closure)|assert$")

Calls = dict[Drop, set[str]]


def reached(start: str, blocks: dict[str, str]) -> set[str]:
    found = set()
    waiting = [start]
    while waiting:
        block = waiting.pop()
        if block not in found:
            found.add(block)
            waiting += NEXT.findall(blocks[block])
    return found


def held(mir: str) -> Calls:
    calls = defaultdict(set)
    for item in ITEM.split(PLACE.sub("", mir)):
        name = NAME.match(item)
        if name is None:
            continue
        types = dict(PARAMETER.findall(item.split("\n", 1)[0]))
        types |= dict(LOCAL.findall(item))
        blocks = dict(BLOCK.findall(item))
        for local in DROP.findall(item):
            calls[Drop(name[1], types[local])].update()
        for block in blocks.values():
            for callee, cleanup in CALL.findall(block):
                for after in reached(cleanup, blocks):
                    for local in DROP.findall(blocks[after]):
                        calls[Drop(name[1], types[local])].add(callee)
    return calls


def only_on_windows(windows: Calls, linux: Calls) -> set[Drop]:
    return {
        drop
        for drop, calls in windows.items()
        if drop not in linux
        or any(not OF_RUST.match(call) for call in calls - linux[drop])
    }


def problems(found: set[Drop], entries: set[Drop]) -> list[str]:
    return [
        f"{what}: {drop.frame}\t{drop.destructor}"
        for what, drops in (
            ("not known", found - entries),
            ("no longer there", entries - found),
        )
        for drop in sorted(drops)
    ]


def runtime(target: str, work: Path) -> Calls:
    mir = work / f"{target}.mir"
    subprocess.run(
        [
            *MIR_OF_THE_LIBRARY,
            "--target",
            target,
            "--",
            *FULL_NAMES,
            f"--emit=mir={mir}",
        ],
        cwd=REPO / "rt",
        env=os.environ | {"CARGO_TARGET_DIR": str(work), "CARGO_INCREMENTAL": "0"},
        check=True,
    )
    return held(mir.read_text(encoding="utf-8"))


def main() -> None:
    with tempfile.TemporaryDirectory() as folder:
        work = Path(folder)
        linux = runtime(LINUX, work)
        found = set()
        for target in WINDOWS:
            found |= only_on_windows(runtime(target, work), linux)
    entries = known(KNOWN.read_text(encoding="utf-8"))
    if wrong := problems(found, set(entries)):
        sys.exit(
            "A recovery on Windows skips these destructors. "
            f"List each in {KNOWN.relative_to(REPO)} with why that is safe:\n"
            + "\n".join(wrong)
        )


if __name__ == "__main__":
    main()
