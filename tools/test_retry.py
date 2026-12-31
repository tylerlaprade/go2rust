from __future__ import annotations

import os
import pathlib
import subprocess
import tempfile
import unittest

RETRY = pathlib.Path(__file__).resolve().parent / "retry.sh"


def retried(failures: int) -> tuple[subprocess.CompletedProcess[str], list[str], int]:
    with tempfile.TemporaryDirectory() as folder:
        root = pathlib.Path(folder)
        sleep = root / "sleep"
        sleep.write_text(f'#!/bin/sh\necho "$1" >> "{root}/waits"\n', encoding="utf-8")
        fetch = root / "fetch"
        fetch.write_text(
            f'#!/bin/sh\necho x >> "{root}/tries"\n'
            f'[ "$(wc -l < "{root}/tries")" -gt {failures} ] || exit 22\necho "got $1"\n',
            encoding="utf-8",
        )
        for script in (sleep, fetch):
            script.chmod(0o755)
        result = subprocess.run(
            [RETRY, fetch, "a file"],
            env={**os.environ, "PATH": f"{root}:{os.environ['PATH']}"},
            capture_output=True,
            text=True,
            check=False,
        )
        waits = root / "waits"
        waited = waits.read_text(encoding="utf-8").split() if waits.exists() else []
        tries = len((root / "tries").read_text(encoding="utf-8").splitlines())
        return result, waited, tries


class Retry(unittest.TestCase):
    def test_a_download_that_works_runs_once(self) -> None:
        result, waited, tries = retried(0)
        self.assertEqual((result.returncode, result.stdout), (0, "got a file\n"))
        self.assertEqual((result.stderr, waited, tries), ("", [], 1))

    def test_each_failure_shows_in_the_log(self) -> None:
        result, waited, tries = retried(2)
        self.assertEqual((result.returncode, result.stdout), (0, "got a file\n"))
        self.assertEqual((waited, tries), (["5", "15"], 3))
        warnings = result.stderr.splitlines()
        self.assertEqual(len(warnings), 2)
        for number, warning in enumerate(warnings, 1):
            self.assertIn(
                f"::warning::try {number} of 4 failed with exit status 22", warning
            )

    def test_gives_up_with_the_command_s_own_status(self) -> None:
        result, waited, tries = retried(9)
        self.assertEqual(result.returncode, 22)
        self.assertEqual((waited, tries), (["5", "15", "45"], 4))


if __name__ == "__main__":
    unittest.main()
