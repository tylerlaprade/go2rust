from __future__ import annotations

import argparse
import sys
from collections import defaultdict
from pathlib import Path
from typing import NamedTuple

KNOWN = Path(__file__).resolve().parent / "skipped_drops/known.tsv"
ANY_FRAME = "*"
TRANSLATED = "translated code"
THROUGH = " through "
RUNTIME = "gort"
NOT_TRANSLATED = {RUNTIME, "_rust_try", "alloc", "core", "std"}
PLANTED = "<gort::skipped_drops::Planted as core::ops::drop::Drop>::drop"


class Drop(NamedTuple):
    frame: str
    destructor: str
    crate: str = RUNTIME

    def entries(self) -> set[Drop]:
        _, through, library = self.frame.partition(THROUGH)
        translated = TRANSLATED + through + library
        place = self.frame if self.crate in NOT_TRANSLATED else translated
        return {Drop(frame, self.destructor) for frame in (ANY_FRAME, place)}


def known(text: str) -> dict[Drop, str]:
    entries = {}
    for line in text.splitlines():
        frame, destructor, reason = line.split("\t")
        if reason.strip() == "":
            sys.exit(f"no reason is given for {destructor} in {frame}")
        entries[Drop(frame, destructor)] = reason
    return entries


def seen(text: str) -> dict[Drop, set[str]]:
    programs = defaultdict(set)
    for line in text.splitlines():
        crate, frame, destructor, program = line.split("\t")
        programs[Drop(frame, destructor, crate)].add(program)
    return programs


def problems(
    drops: dict[Drop, set[str]], entries: dict[Drop, str], *, every: bool
) -> list[str]:
    if not any(drop.destructor == PLANTED for drop in drops):
        return ["the planted destructor is not in the report"]
    used = set()
    found = []
    for drop, programs in sorted(drops.items()):
        matches = drop.entries() & entries.keys()
        used |= matches
        if not matches:
            some = ", ".join(sorted(programs)[:3])
            found.append(
                f"not known: {drop.frame}\t{drop.destructor}\t{len(programs)}: {some}"
            )
    if every:
        found += [
            f"never seen: {drop.frame}\t{drop.destructor}"
            for drop in entries
            if drop not in used
        ]
    return found


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--every", action="store_true")
    parser.add_argument("reports", nargs="+", type=Path)
    args = parser.parse_args()
    drops = seen("".join(path.read_text(encoding="utf-8") for path in args.reports))
    found = problems(drops, known(KNOWN.read_text(encoding="utf-8")), every=args.every)
    print("\n".join(found) or f"all {len(drops)} skipped destructors are known")
    return int(found != [])


if __name__ == "__main__":
    sys.exit(main())
