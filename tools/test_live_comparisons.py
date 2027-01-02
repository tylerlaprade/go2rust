from __future__ import annotations

import unittest
from datetime import date

from live_comparisons import newest_run, overdue, updated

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

    def test_every_branch_is_compared_with_the_newest_record_of_master(self) -> None:
        def artifact(
            run: int, branch: str, day: int, *, expired: bool = False
        ) -> dict[str, object]:
            return {
                "workflow_run": {"id": run, "head_branch": branch},
                "created_at": f"2026-12-{day:02}T00:00:00Z",
                "expired": expired,
            }

        master = [artifact(1, "master", 1), artifact(2, "master", 2)]
        others = [artifact(3, "master", 3, expired=True), artifact(4, "a-change", 4)]
        self.assertEqual(newest_run(master + others), 2)
        with self.assertRaises(SystemExit):
            newest_run(others)


if __name__ == "__main__":
    unittest.main()
