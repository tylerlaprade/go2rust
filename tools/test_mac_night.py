from __future__ import annotations

import os
import re
import signal
import subprocess
import sys
import tempfile
import time
import unittest
from datetime import datetime, timedelta
from functools import partial
from pathlib import Path
from typing import TYPE_CHECKING
from unittest.mock import Mock, patch

import mac_checks
import mac_night
from mac_night import Night, OutOfSwapError, Rounds, Runner, now, results

if TYPE_CHECKING:
    from collections.abc import Callable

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

    def note(self, names: list[str], commit: str) -> None:
        for name in names:
            self.rounds.passed[name] = {"commit": commit, "at": mac_night.stamp()}
        self.rounds.save()

    def test_a_round_is_carried_over_several_nights(self) -> None:
        self.note(["b", "d"], "one")
        later = Rounds(self.file)
        self.assertEqual(later.left(NAMES), ["XFAIL/c", "a"])
        self.assertFalse(later.finish(NAMES, "one"))

    def test_what_changed_since_it_passed_goes_first(self) -> None:
        self.note(NAMES, "one")
        self.rounds.state["round"]["began"] = mac_night.stamp()
        self.changes["one"] = ["tests/XFAIL/c/main.go", "rules/calls.go", "go.mod"]
        self.assertEqual(self.rounds.left(NAMES), ["XFAIL/c", "a", "b", "d"])

    def test_a_change_after_a_pass_opens_that_fixture_again(self) -> None:
        self.note(NAMES, "one")
        self.assertEqual(self.rounds.left(NAMES), [])
        self.changes["one"] = ["tests/d/expected_output.txt"]
        self.assertEqual(self.rounds.left(NAMES), ["d"])

    def test_what_failed_last_night_goes_before_everything(self) -> None:
        self.rounds.state["failed"] = ["d"]
        self.assertEqual(self.rounds.left(NAMES)[0], "d")

    def test_rounds_take_turns_between_profiles(self) -> None:
        for commit, profile in (("one", "dev"), ("two", "release"), ("three", "dev")):
            self.assertEqual(self.rounds.profile, profile)
            self.note(NAMES[:2], "zero")
            self.note(NAMES[2:], commit)
            self.assertTrue(self.rounds.finish(NAMES, commit))
        self.assertEqual([r["commits"] for r in self.rounds.state["rounds"]], [2] * 3)

    def test_a_night_is_skipped_only_when_both_profiles_passed_as_it_is(self) -> None:
        self.assertFalse(self.rounds.nothing_new(NAMES))
        self.note(NAMES, "one")
        self.assertTrue(self.rounds.finish(NAMES, "one"))
        self.assertFalse(self.rounds.nothing_new(NAMES))
        self.note(NAMES, "one")
        self.assertTrue(self.rounds.finish(NAMES, "one"))
        self.assertTrue(self.rounds.nothing_new(NAMES))
        self.assertFalse(self.rounds.nothing_new([*NAMES, "new"]))
        self.rounds.state["failed"] = ["runtime tests"]
        self.assertFalse(self.rounds.nothing_new(NAMES))
        self.rounds.state["failed"] = []
        self.changes["one"] = ["rt/src/lib.rs"]
        self.assertFalse(self.rounds.nothing_new(NAMES))


class RecordTest(unittest.TestCase):
    def finish(
        self, night: Night, statuses: list[dict], changes: str = ""
    ) -> tuple[int, list[tuple]]:
        with (
            patch.object(mac_night, "tree", return_value=("one", changes)),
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

    def test_a_check_out_of_time_is_named_and_neither_passed_nor_failed(self) -> None:
        night = self.night()
        night.note("translator tests, small", passed=None)
        self.assertEqual(self.finish(night, []), (1, [("one", "pending")]))
        self.assertIn("no time for translator tests, small", night.words())
        self.assertEqual(night.rounds.passed, {})

    def test_a_night_stopped_for_swap_keeps_its_passes_and_blames_no_one(self) -> None:
        for there, recorded in (([], [("one", "pending")]), (["success"], [])):
            night = self.night()
            night.note("a", passed=True)
            night.stopped = "stopped because swap grew by more than 4 GiB"
            statuses = [{"context": mac_checks.CONTEXT, "state": s} for s in there]
            self.assertEqual(self.finish(night, statuses), (1, recorded))
            self.assertIn("swap grew", night.words())
            self.assertEqual(list(Rounds(night.rounds.file).passed), ["a"])

    def test_nothing_counts_when_the_files_changed(self) -> None:
        night = self.night()
        night.rounds.passed["b"] = earlier = {"commit": "zero", "at": "then"}
        for name, passed in (("a", True), ("b", True), ("d", False)):
            night.note(name, passed=passed)
        self.assertEqual(self.finish(night, [], " M rt"), (1, [("one", "pending")]))
        self.assertIn("the files changed", night.words())
        self.assertEqual(Rounds(night.rounds.file).passed, {"b": earlier})

    def printing(
        self,
        lines: list[str],
        _: list[str],
        *,
        code: bool | None,
        read: Callable,
        end: datetime,
    ) -> bool | None:
        self.assertLess(end, now())
        read(lines)
        return code

    def test_a_runner_that_fails_without_a_failed_fixture_is_a_failure(self) -> None:
        for lines, code, failed in (
            (["a ok", "b ok"], True, []),
            (["a ok", "b ok"], False, ["the fixture runner"]),
            (["a ok"], True, ["the fixture runner"]),
            (["a run", "b ok"], False, ["a"]),
            (["a ok"], None, []),
        ):
            with self.subTest(lines=lines, code=code):
                night = self.night()
                run = partial(self.printing, lines, code=code)
                night.fixtures(Mock(run=run, end=now()), ["a", "b"])
                self.assertEqual(night.failed, failed)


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
        command = ["bash", "-c", "sleep 60 & echo $!; sleep 60"]
        printed: list[str] = []
        self.assertIsNone(runner.run(command, Path("/"), read=printed.extend))
        self.wait_for(int(printed[0]), "")
        self.assertLess(time.monotonic() - started, 30)
        self.assertIsNone(runner.run(["false"], Path("/")))

    def test_a_stop_or_a_kill_of_the_job_reaches_what_its_commands_started(
        self,
    ) -> None:
        program = "import os, time; print(os.getpid(), flush=True); time.sleep(300)"
        command = ["bash", "-c", '"$@" & wait', "_", sys.executable, "-c", program]
        script = (
            "import sys; from datetime import timedelta; from pathlib import Path; "
            "import mac_night; mac_night.swap_used = lambda: 0; "
            "mac_night.Runner(mac_night.now() + timedelta(minutes=5), Path('/nowhere'), 'dev')"
            ".run(sys.argv[1:], Path('/'))"
        )
        with subprocess.Popen(
            [sys.executable, "-B", "-c", script, *command],
            cwd=mac_checks.REPO / "tools",
            stdout=subprocess.PIPE,
            text=True,
            start_new_session=True,
        ) as job:
            try:
                started = next(int(line) for line in job.stdout if line[0].isdigit())
                os.killpg(job.pid, signal.SIGSTOP)
                self.wait_for(started, "T")
                os.killpg(job.pid, signal.SIGCONT)
                self.wait_for(started, "S")
            finally:
                os.killpg(job.pid, signal.SIGKILL)
            self.wait_for(started, "")

    def wait_for(self, pid: int, state: str) -> None:
        command = ["ps", "-o", "stat=", "-p", str(pid)]
        for _ in range(100):
            found = subprocess.run(
                command, check=False, stdout=subprocess.PIPE, text=True
            ).stdout.strip()
            if found[:1].replace("Z", "") == state:
                return
            time.sleep(0.1)
        self.fail(f"process {pid} is in state {found!r}, not {state!r}")

    def test_what_a_command_prints_once_it_is_being_stopped_is_not_a_result(
        self,
    ) -> None:
        runner = self.runner(0.5, [0])
        read: list[str] = []
        stopping = mac_night.kill_all_but

        def slowly(kept: set[int]) -> None:
            time.sleep(1)
            stopping(kept)

        with patch.object(mac_night, "kill_all_but", slowly):
            command = ["bash", "-c", "echo a ok; sleep 1; echo b run; sleep 60"]
            self.assertIsNone(runner.run(command, Path("/"), read=read.extend))
        self.assertEqual(read, ["a ok\n"])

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
