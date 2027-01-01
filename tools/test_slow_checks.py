import pathlib
import re
import unittest

import slow_checks

WORKFLOW = (
    pathlib.Path(__file__).resolve().parent.parent
    / ".github"
    / "workflows"
    / slow_checks.WORKFLOW
)


class SlowChecks(unittest.TestCase):
    def test_a_break_counts_once_however_long_it_lasts(self) -> None:
        for runs, times in (
            ([{"a"}], 1),
            ([{"a"}, {"a"}, {"a"}], 1),
            ([{"a"}, set(), {"a"}], 2),
            ([{"a"}, {"b"}, {"a"}, {"a"}, set()], 2),
            ([set(), {"a"}], 1),
            ([{"b"}, set()], 0),
        ):
            with self.subTest(runs):
                self.assertEqual(slow_checks.times_broken("a", runs), times)

    def test_it_names_what_failed_and_what_landed(self) -> None:
        said = slow_checks.report([{"b", "a"}, set()], "URL", ["1 One", "2 Two"])
        self.assertEqual(
            said,
            "Failed: a, b. 2 landed since they all passed, all at URL, oldest first: 1 One; 2 Two",
        )

    def test_a_second_break_in_a_month_sends_it_back_to_the_gate(self) -> None:
        said = slow_checks.report([{"a", "b"}, set(), {"a"}], "URL", ["1 One"])
        self.assertIn("a broke 2 separate times in 30 days, so it goes back", said)
        self.assertNotIn("b broke", said)

    def test_it_says_when_they_never_passed(self) -> None:
        said = slow_checks.report([{"a"}], None, [])
        self.assertIn("never all passed", said)

    def test_only_checks_that_broke_count(self) -> None:
        jobs = [
            {"name": "a", "conclusion": "failure"},
            {"name": "b", "conclusion": "timed_out"},
            {"name": "c", "conclusion": "cancelled"},
            {"name": "d", "conclusion": "success"},
            {"name": "report", "conclusion": "failure"},
        ]
        self.assertEqual(slow_checks.broken_checks(jobs), {"a", "b"})

    def test_a_check_that_hangs_fails_before_its_job_is_cancelled(self) -> None:
        text = WORKFLOW.read_text(encoding="utf-8").split("\njobs:\n", 1)[1]
        for job in re.split(r"(?m)^  (?=[\w-]+:\n)", text)[1:]:
            name = job.partition(":")[0]
            whole = re.search(r"(?m)^    timeout-minutes: (\d+)$", job)
            steps = re.findall(r"(?m)^        timeout-minutes: (\d+)$", job)
            with self.subTest(name):
                self.assertIsNotNone(whole)
                if name != slow_checks.REPORT:
                    self.assertTrue(steps)
                    self.assertLess(sum(map(int, steps)), int(whole[1]))

    def test_the_report_waits_for_every_check(self) -> None:
        text = WORKFLOW.read_text(encoding="utf-8").split("\njobs:\n", 1)[1]
        jobs = re.findall(r"(?m)^  ([\w-]+):\n", text)
        needed = re.search(r"  report:\n    needs: \[(.+)\]\n", text)
        self.assertIsNotNone(needed)
        self.assertEqual([*needed[1].split(", "), slow_checks.REPORT], jobs)


if __name__ == "__main__":
    unittest.main()
