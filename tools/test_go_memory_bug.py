from __future__ import annotations

import unittest

from go_memory_bug import problem


class GoMemoryBug(unittest.TestCase):
    def test_an_open_issue_passes(self) -> None:
        self.assertEqual(problem("open", "go1.27.5", None), "")

    def test_a_closed_issue_asks_which_release_has_the_fix(self) -> None:
        self.assertIn("FIXED_IN", problem("closed", "go1.27.5", None))

    def test_the_release_with_the_fix_and_later_ones_fail(self) -> None:
        for ours, fails in {
            "go1.27.5": False,
            "go1.27.6": True,
            "go1.27.10": True,
            "go1.28": True,
        }.items():
            with self.subTest(ours):
                self.assertEqual(bool(problem("closed", ours, "go1.27.6")), fails)


if __name__ == "__main__":
    unittest.main()
