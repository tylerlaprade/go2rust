from __future__ import annotations

import tempfile
import unittest
from collections import Counter
from pathlib import Path
from unittest import mock

import moving_goroutines as moving


class MovingGoroutines(unittest.TestCase):
    def test_every_patch_still_fits_the_runtime(self) -> None:
        with tempfile.TemporaryDirectory() as work:
            for name, patches in moving.RUNTIMES.items():
                with self.subTest(name):
                    copied = moving.copy_runtime(Path(work) / name, patches)
                    changed = [
                        file.name
                        for file in (moving.REPO / "rt" / "src").glob("*.rs")
                        if (copied / "src" / file.name).read_bytes()
                        != file.read_bytes()
                    ]
                    self.assertEqual(bool(changed), bool(patches))

    def test_only_runs_that_are_all_right_pass(self) -> None:
        for counts, passes in (
            ({"right": 3}, True),
            ({}, False),
            ({"right": 3, "wrong": 1}, False),
            ({"right": 3, "hung": 1}, False),
        ):
            with self.subTest(counts):
                self.assertEqual(moving.stays_right(Counter(counts)), passes)

    def test_a_run_past_its_limit_is_hung(self) -> None:
        with (
            tempfile.TemporaryDirectory() as work,
            mock.patch.object(moving, "LONGEST_RUN", 1),
            mock.patch.object(moving, "stacks", return_value="where it waits"),
        ):
            program = Path(work) / "waits"
            program.write_text("#!/bin/sh\nexec sleep 30\n", encoding="utf-8")
            program.chmod(0o755)
            result, said = moving.run_once(program, "", b"")
        self.assertEqual((result, said), ("hung", "where it waits"))

    def test_finds_programs_that_start_goroutines(self) -> None:
        names = moving.with_goroutines(moving.REPO / "tests")
        self.assertIn("worker_pools", names)
        self.assertNotIn("hello_world", names)


if __name__ == "__main__":
    unittest.main()
