from __future__ import annotations

import re
from itertools import product
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Iterator

MOST_FAULTS = 8


def faults(text: str, repairs: dict[str, str]) -> list[tuple[int, int, str]]:
    found = [
        (match.start(), match.end(), match.expand(repair))
        for pattern, repair in repairs.items()
        for match in re.finditer(pattern, text)
    ]
    apart: list[tuple[int, int, str]] = []
    for start, end, repair in sorted(found, key=lambda f: (f[0], -f[1])):
        if not apart or start >= apart[-1][1]:
            apart.append((start, end, repair))
    return apart


def repaired(text: str, repairs: dict[str, str]) -> Iterator[str]:
    places = faults(text, repairs)
    if len(places) > MOST_FAULTS:
        raise ValueError(f"{len(places)} faulty parts in one statement:\n{text}")
    for chosen in product([False, True], repeat=len(places)):
        if not any(chosen):
            continue
        changed = text
        for repair, (start, end, by) in reversed([*zip(chosen, places, strict=True)]):
            if repair:
                changed = changed[:start] + by + changed[end:]
        yield changed
