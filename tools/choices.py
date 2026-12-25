from __future__ import annotations

import hashlib
from typing import TypeVar

T = TypeVar("T")


class Choices:
    def __init__(self, seed: int) -> None:
        self.seed = seed
        self.made = 0

    def number(self, low: int, high: int) -> int:
        self.made += 1
        digest = hashlib.sha256(f"{self.seed} {self.made}".encode()).digest()
        return low + int.from_bytes(digest[:8]) % (high - low + 1)

    def pick(self, options: list[T]) -> T:
        return options[self.number(0, len(options) - 1)]

    def one_in(self, n: int) -> bool:
        return self.number(1, n) == 1
