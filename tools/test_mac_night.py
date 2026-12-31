from __future__ import annotations

import re
import tempfile
import time
import unittest
from datetime import timedelta
from pathlib import Path
from unittest.mock import patch

import mac_checks
import mac_night
from mac_night import Night, OutOfSwapError, Rounds, Runner, now, results

NAMES = ["a", "b", "XFAIL/c", "d"]


class RoundsTest(unittest.TestCase):
    def setUp(self) -> None:
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.file = Path(folder.name) / "state" / "rounds.json"
        self.changes: dict[str, list[str]] = {}
        changes = patch.object(
            mac_night,
            "changes_since",
            side_effect=lambda commit, *_: self.changes.get(commit, []),
        )
        changes.start()
        self.addCleanup(changes.stop)
        self.rounds = Rounds(self.file)

    def test_a_round_is_carried_over_several_nights(self) -> None:
        self.rounds.note_pass("b", "one")
        self.rounds.note_pass("d", "one")
        later = Rounds(self.file)
        self.assertEqual(later.left(NAMES), ["XFAIL/c", "a"])
        self.assertFalse(later.finish(NAMES, "one"))

    def test_what_changed_since_it_passed_goes_first(self) -> None:
        for name in NAMES:
            self.rounds.note_pass(name, "one")
        self.rounds.state["round"]["began"] = mac_night.stamp()
        self.changes["one"] = ["tests/XFAIL/c/main.go", "rules/calls.go", "go.mod"]
        self.assertEqual(self.rounds.left(NAMES), ["XFAIL/c", "a", "b", "d"])

    def test_a_change_after_a_pass_opens_that_fixture_again(self) -> None:
        for name in NAMES:
            self.rounds.note_pass(name, "one")
        self.assertEqual(self.rounds.left(NAMES), [])
        self.changes["one"] = ["tests/d/expected_output.txt"]
        self.assertEqual(self.rounds.left(NAMES), ["d"])

    def test_what_failed_last_night_goes_before_everything(self) -> None:
        self.rounds.state["failed"] = ["d"]
        self.assertEqual(self.rounds.left(NAMES)[0], "d")

    def test_rounds_take_turns_between_profiles(self) -> None:
        for commit, profile in (("one", "dev"), ("two", "release"), ("three", "dev")):
            self.assertEqual(self.rounds.profile, profile)
            for name in NAMES[:2]:
                self.rounds.note_pass(name, "zero")
            for name in NAMES[2:]:
                self.rounds.note_pass(name, commit)
            self.assertTrue(self.rounds.finish(NAMES, commit))
        self.assertEqual([r["commits"] for r in self.rounds.state["rounds"]], [2] * 3)

    def test_a_night_with_nothing_new_is_skipped_only_after_a_round(self) -> None:
        self.rounds.state["nights"] = [{"commit": "one"}]
        self.assertFalse(self.rounds.nothing_new())
        self.rounds.state["rounds"] = [{"commit": "one"}]
        self.assertTrue(self.rounds.nothing_new())
        self.changes["one"] = ["rt/src/lib.rs"]
        self.assertFalse(self.rounds.nothing_new())


class RecordTest(unittest.TestCase):
    def finish(self, night: Night, statuses: list[dict]) -> tuple[int, list[tuple]]:
        with (
            patch.object(mac_night, "tree", return_value=("one", "")),
            patch.object(mac_night, "changes_since", return_value=[]),
            patch.object(mac_night, "github", return_value={"statuses": statuses}),
            patch.object(mac_night, "record") as record,
        ):
            code = night.finish(0)
        return code, [call.args[:2] for call in record.call_args_list]

    def night(self) -> Night:
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        return Night(Rounds(Path(folder.name) / "rounds.json"), "one", NAMES)

    def test_a_night_never_reads_as_a_pass(self) -> None:
        night = self.night()
        with patch.object(mac_night, "changes_since", return_value=[]):
            for name in NAMES:
                night.note(name, passed=True)
        self.assertEqual(self.finish(night, []), (0, [("one", "pending")]))
        self.assertIn("Not a full pass: 4 of 4 dev fixtures", night.words())

    def test_a_result_that_is_already_there_is_kept(self) -> None:
        there = [{"context": mac_checks.CONTEXT, "state": "success"}]
        self.assertEqual(self.finish(self.night(), there), (0, []))

    def test_a_failure_is_recorded_and_fails_the_night(self) -> None:
        night = self.night()
        night.note("a", passed=False)
        there = [{"context": mac_checks.CONTEXT, "state": "success"}]
        self.assertEqual(self.finish(night, there), (1, [("one", "failure")]))
        self.assertNotIn("a", night.rounds.passed)

    def test_a_check_out_of_time_neither_passed_nor_failed(self) -> None:
        night = self.night()
        night.note("a", passed=None)
        self.assertEqual((night.passed, night.failed), ([], []))
        self.assertEqual(night.rounds.passed, {})


class RunnerTest(unittest.TestCase):
    def runner(self, seconds: float, swap: list[int]) -> Runner:
        used = iter(swap)
        last = swap[-1]
        for name, value in (("WATCH_SECONDS", 0.05), ("swap_used", None)):
            fake = (lambda: next(used, last)) if value is None else value
            patched = patch.object(mac_night, name, fake)
            patched.start()
            self.addCleanup(patched.stop)
        end = now() + timedelta(seconds=seconds)
        return Runner(end, Path("/nowhere"), "dev")

    def test_the_time_limit_stops_a_command_and_what_it_started(self) -> None:
        runner = self.runner(0.3, [0])
        started = time.monotonic()
        self.assertIsNone(runner.run(["bash", "-c", "sleep 60 & sleep 60"], Path("/")))
        self.assertLess(time.monotonic() - started, 30)
        self.assertIsNone(runner.run(["false"], Path("/")))

    def test_growing_swap_stops_the_night(self) -> None:
        runner = self.runner(60, [5, 6 + mac_night.SWAP_LIMIT])
        with self.assertRaises(OutOfSwapError):
            runner.run(["sleep", "60"], Path("/"))

    def test_a_command_passes_or_fails_by_its_status(self) -> None:
        runner = self.runner(60, [0])
        found = [runner.run([name], Path("/")) for name in ("true", "false")]
        self.assertEqual(found, [True, False])


class FixturesTest(unittest.TestCase):
    def test_only_the_runners_own_lines_are_results(self) -> None:
        lines = ["b ok\n", "a ok\n", "a run\n", "b build\n", "error: b ok\n", "c ok\n"]
        found = list(results(lines, ["a", "b", "c"]))
        self.assertEqual(found, [("a", True), ("b", False), ("c", True)])

    def test_heavy_fixtures_stay_off_the_mac_here(self) -> None:
        names = mac_checks.fixtures(heavy=False)
        self.assertGreater(len(names), 2000)
        stress = (mac_checks.REPO / "tools/mac-stress.txt").read_text(encoding="utf-8")
        heavy = [n for n in names if re.search(stress.strip(), n.split("/")[-1])]
        self.assertEqual(heavy, [])
        self.assertTrue(set(mac_checks.here("dev")) <= set(names))
        self.assertTrue(set(mac_checks.here("release")) <= set(names))


if __name__ == "__main__":
    unittest.main()
