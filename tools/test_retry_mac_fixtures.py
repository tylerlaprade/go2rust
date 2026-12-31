from __future__ import annotations

import unittest
from unittest.mock import Mock

from retry_mac_fixtures import retry

RUN = {"conclusion": "cancelled", "run_attempt": 1}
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


class RetryMacFixtures(unittest.TestCase):
    def test_only_the_job_that_never_started(self) -> None:
        jobs = [PASSED, NO_MAC, dict(PASSED, conclusion="skipped"), VERDICT]
        for attempt in (1, 2):
            api = Mock(
                side_effect=[
                    dict(RUN, run_attempt=attempt),
                    {"jobs": jobs},
                    [{"annotation_level": "warning"}, FAILURE],
                    {},
                ]
            )
            retry(api, 9, attempt)
            api.assert_called_with("actions/runs/9/rerun-failed-jobs", post={})

    def test_stop_at_three_and_ignore_old_events(self) -> None:
        for attempt in (1, 3):
            api = Mock(side_effect=[dict(RUN, run_attempt=3), {"jobs": [NO_MAC]}])
            retry(api, 9, attempt)
            self.assertFalse(any("post" in c.kwargs for c in api.call_args_list))

    def test_a_failure_in_a_canceled_run_is_not_hidden(self) -> None:
        stopped = dict(NO_MAC, name="intel", runner_id=5, steps=[{}])
        for jobs in (
            [NO_MAC, dict(PASSED, name="intel", conclusion="failure"), VERDICT],
            [NO_MAC, dict(PASSED, name="intel", conclusion="timed_out")],
            [NO_MAC, stopped, dict(VERDICT, conclusion="failure")],
        ):
            for attempt in (1, 3):
                api = Mock(side_effect=[dict(RUN, run_attempt=attempt), {"jobs": jobs}])
                with self.assertRaisesRegex(SystemExit, "failed among .'mac', 'intel'"):
                    retry(api, 9, attempt)

    def test_never_retry_an_unexplained_cancellation(self) -> None:
        for jobs, notes in (
            ([dict(NO_MAC, runner_id=5)], [FAILURE]),
            ([dict(NO_MAC, steps=[{}])], [FAILURE]),
            ([NO_MAC], []),
            ([NO_MAC], [A_DAY]),
            ([NO_MAC], [FAILURE, dict(FAILURE, message="another error")]),
        ):
            api = Mock(side_effect=[RUN, {"jobs": jobs}, notes])
            retry(api, 9, 1)
            self.assertFalse(any("post" in c.kwargs for c in api.call_args_list))
