from __future__ import annotations

import unittest
from unittest.mock import Mock

from retry_mac_fixtures import retry

RUN = {"conclusion": "failure", "run_attempt": 1}
NO_MAC = {"id": 17, "conclusion": "cancelled", "runner_id": 0, "steps": []}
FAILURE = {
    "annotation_level": "failure",
    "message": "The job was not acquired by Runner of type hosted even after multiple attempts",
}


class RetryMacFixtures(unittest.TestCase):
    def test_only_the_job_that_never_started(self) -> None:
        jobs = [{"conclusion": "success"}, NO_MAC, {"conclusion": "skipped"}]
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
            api.assert_called_with("actions/runs/9/rerun-failed-jobs", post=True)

    def test_stop_at_three_and_ignore_old_events(self) -> None:
        for attempt in (1, 3):
            api = Mock(return_value=dict(RUN, run_attempt=3))
            retry(api, 9, attempt)
            self.assertLessEqual(api.call_count, 1)

    def test_never_retry_a_real_failure_or_an_unexplained_cancellation(self) -> None:
        for jobs, notes in (
            ([NO_MAC, {"conclusion": "failure"}], [FAILURE]),
            ([dict(NO_MAC, runner_id=5)], [FAILURE]),
            ([dict(NO_MAC, steps=[{}])], [FAILURE]),
            ([NO_MAC], []),
            ([NO_MAC], [FAILURE, dict(FAILURE, message="another error")]),
        ):
            api = Mock(side_effect=[RUN, {"jobs": jobs}, notes])
            retry(api, 9, 1)
            self.assertFalse(any(c.kwargs.get("post") for c in api.call_args_list))
