from __future__ import annotations

import unittest
from datetime import date

from live_comparisons import overdue, updated

EVERY = {"old", "today", "new"}
BEFORE = {"old": "2026-12-01", "today": "2026-12-01", "deleted": "2026-12-01"}


class LiveComparisons(unittest.TestCase):
    def record(self, day: date) -> dict[str, str]:
        return updated(BEFORE, EVERY, ["today", "deleted"], day)

    def test_a_comparison_moves_the_date_and_a_new_fixture_starts_today(self) -> None:
        now = "2026-12-15"
        self.assertEqual(
            self.record(date(2026, 12, 15)),
            {"old": "2026-12-01", "today": now, "new": now},
        )

    def test_only_a_comparison_older_than_the_limit_fails(self) -> None:
        for day, late in ((15, 0), (16, 1)):
            now = date(2026, 12, day)
            self.assertEqual(len(overdue(self.record(now), now)), late)


if __name__ == "__main__":
    unittest.main()
