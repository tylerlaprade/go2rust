from __future__ import annotations

import unittest
from unittest.mock import Mock

from mac_verdict import sort_jobs, verdict
from test_retry_mac_fixtures import A_DAY, FAILURE, NO_MAC, PASSED, VERDICT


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


if __name__ == "__main__":
    unittest.main()
