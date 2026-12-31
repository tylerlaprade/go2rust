import os
import re
import subprocess
import unittest
from pathlib import Path
from tempfile import TemporaryDirectory

import mac_checks

ROOT = Path(__file__).resolve().parents[1]


GH = """echo "$*" >> "$TRACE"
case "$*" in
  *dispatches*) echo 42 ;;
  *force-cancel) ;;
  *runs/42/jobs*) echo 'trial: done' ;;
  *runs/42)
    n=$(cat "$TRACE.polls" 2>/dev/null || echo 0)
    echo $((n + 1)) > "$TRACE.polls"
    [ "$n" -ge "${OFFLINE:-0}" ] || exit 1
    echo "{\\"status\\":\\"completed\\",\\"conclusion\\":\\"${RESULT:-success}\\"}" ;;
esac"""


class Trial(unittest.TestCase):
    def trial(self, *args: str, success: bool = True, **settings: str) -> str:
        with TemporaryDirectory() as temp:
            for command, body in {
                "heavy": 'echo "local $*"; exit "${LOCAL:-0}"',
                "sleep": "",
                "go": "printf 'darwin\\narm64\\n'",
                "gh": GH,
                "git": 'case "$1" in push) echo "$*" >> "$TRACE";; *) exec "$REAL_GIT" "$@";; esac',
            }.items():
                path = Path(temp, command)
                path.write_text("#!/bin/sh\n" + body + "\n")
                path.chmod(0o755)
            trace = Path(temp, "trace")
            trace.touch()
            result = subprocess.run(
                [str(ROOT / "tools/trial"), *args],
                cwd=ROOT,
                text=True,
                capture_output=True,
                check=False,
                env={
                    **os.environ,
                    **settings,
                    "PATH": temp + os.pathsep + os.environ["PATH"],
                    "TRACE": str(trace),
                    "REAL_GIT": subprocess.check_output(
                        ["which", "git"], text=True
                    ).strip(),
                },
            )
            self.assertEqual(result.returncode == 0, success, result.stderr)
            return trace.read_text() + result.stdout

    def test_local(self) -> None:
        log = self.trial("darwin/arm64", "hello_world")
        self.assertIn("local ", log)
        self.assertNotIn("push", log)

    def test_remote(self) -> None:
        for system, test in [
            ("darwin/arm64", "XFAIL/fifty_thousand_waiting_goroutines"),
            ("windows/arm64", "hello_world"),
            ("linux/amd64", "cmd/go2rust/TestCargoTestDoesWhatGoTestDoes"),
        ]:
            log = self.trial(system, test)
            self.assertIn("trial.yml/dispatches", log)
            self.assertIn("ref=master", log)
            self.assertIn(f'inputs[system]=["{system}"]', log)
            self.assertIn(f"inputs[test]={test}", log)
            self.assertIn("--delete", log)
            self.assertNotIn("force-cancel", log)
            self.assertNotIn("local ", log)

    def test_a_failure_anywhere_fails_the_trial(self) -> None:
        both = "darwin/arm64,linux/amd64"
        for settings in (
            {"LOCAL": "1"},
            {"RESULT": "failure"},
            {"RESULT": "cancelled"},
        ):
            with self.subTest(settings):
                log = self.trial(both, "hello_world", success=False, **settings)
                self.assertIn("local ", log)
                self.assertIn("runs/42/jobs", log)
                self.assertIn("--delete", log)
                self.assertNotIn("passed", log)

    def test_only_a_lost_connection_cancels_the_run(self) -> None:
        log = self.trial("linux/amd64", "hello_world", OFFLINE="3")
        self.assertNotIn("force-cancel", log)
        log = self.trial("linux/amd64", "hello_world", success=False, OFFLINE="9")
        self.assertIn("force-cancel", log)
        self.assertIn("--delete", log)

    def test_one_remote_run(self) -> None:
        log = self.trial(
            "linux/amd64,darwin/arm64,linux/amd64,windows/arm64", "hello_world"
        )
        self.assertEqual(log.count("trial.yml/dispatches"), 1)
        self.assertIn('inputs[system]=["linux/amd64","windows/arm64"]', log)
        self.assertIn("local ", log)

    def test_invalid(self) -> None:
        for system, test in [
            ("self-hosted", "hello_world"),
            ("linux/arm64", "../rules"),
            ("linux/amd64", "hello_world;exit"),
            ("linux/arm64", ""),
            ("linux/arm64", "cmd/go2rust/TestThatDoesNotExist"),
            ("darwin/arm64", "no_such_fixture"),
        ]:
            self.assertEqual(self.trial(system, test, success=False), "")

    def test_the_mac_here_never_gets_what_its_own_checks_leave_out(self) -> None:
        stress = re.compile((ROOT / "tools/mac-stress.txt").read_text().strip())
        for kind in ("dev", "release"):
            for name in mac_checks.checks(kind):
                with self.subTest(name):
                    self.assertEqual(
                        bool(stress.search(name.removeprefix("XFAIL/"))),
                        name in mac_checks.only_hosted(kind),
                    )
