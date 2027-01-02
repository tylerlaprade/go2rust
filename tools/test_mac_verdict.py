from __future__ import annotations

import unittest
from unittest.mock import Mock

from mac_verdict import overdue, sort_jobs, verdict

NO_MAC = {
    "id": 17,
    "name": "mac",
    "conclusion": "cancelled",
    "runner_id": 0,
    "steps": [],
}
PASSED = {"name": "linux", "conclusion": "success"}
VERDICT = {"name": "verdict", "conclusion": "cancelled", "runner_id": 5, "steps": [{}]}
FAILURE = {
    "annotation_level": "failure",
    "message": "The job was not acquired by Runner of type hosted even after multiple attempts",
}
A_DAY = {
    "annotation_level": "failure",
    "message": "The job has exceeded the maximum execution time while awaiting a runner for 24h0m0s",
}


def state(jobs: list[dict], notes: list[dict]) -> str:
    return verdict(*sort_jobs(Mock(return_value=notes), jobs))[0]


class MacVerdict(unittest.TestCase):
    def test_a_job_without_a_mac_is_neither_passed_nor_failed(self) -> None:
        for reason in (FAILURE, A_DAY):
            with self.subTest(reason=reason["message"]):
                self.assertEqual(state([PASSED, NO_MAC, VERDICT], [reason]), "pending")

    def test_a_failure_counts_even_when_another_job_got_no_mac(self) -> None:
        failed = dict(NO_MAC, conclusion="failure", runner_id=5, steps=[{}])
        self.assertEqual(state([failed, NO_MAC], [FAILURE]), "failure")

    def test_a_job_stopped_for_any_other_reason_failed(self) -> None:
        for job, notes in (
            (dict(NO_MAC, runner_id=5, steps=[{}]), [FAILURE]),
            (NO_MAC, []),
            (NO_MAC, [dict(FAILURE, message="another error")]),
            (dict(NO_MAC, conclusion="timed_out"), [FAILURE]),
        ):
            with self.subTest(job=job, notes=notes):
                self.assertEqual(state([PASSED, job], notes), "failure")

    def test_every_job_passing_is_a_pass(self) -> None:
        skipped = dict(PASSED, conclusion="skipped")
        self.assertEqual(state([PASSED, skipped, VERDICT], []), "success")

    def test_two_weeks_without_a_full_result_fail(self) -> None:
        run = {
            "event": "schedule",
            "workflow_id": 7,
            "created_at": "2027-01-20T20:17:00Z",
        }
        for older, passes, event, late in (
            ([{}], [], "schedule", True),
            ([{}], [{}], "schedule", False),
            ([], [], "schedule", False),
            ([{}], [], "workflow_dispatch", False),
        ):
            with self.subTest(older=older, passes=passes, event=event):
                api = Mock(
                    side_effect=[{"workflow_runs": older}, {"workflow_runs": passes}]
                )
                self.assertEqual(overdue(api, run | {"event": event}) is not None, late)
                paths = [call.args[0] for call in api.call_args_list]
                for path, words in zip(
                    paths, ("created=<", "status=success&created=>="), strict=False
                ):
                    self.assertTrue(path.startswith("actions/workflows/7/runs?"))
                    self.assertTrue(path.endswith(f"{words}2027-01-06T20:17:00Z"))


if __name__ == "__main__":
    unittest.main()
