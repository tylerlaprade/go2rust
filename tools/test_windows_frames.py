from __future__ import annotations

import subprocess
import tempfile
import unittest
from pathlib import Path

from skipped_drops import Drop
from windows_frames import held, only_on_windows, problems

RUSTC = ("rustc", "--crate-type=lib", "--crate-name=sample", "-Awarnings")
SHARED = """
pub struct Guard(pub u8);
impl Drop for Guard { fn drop(&mut self) { std::hint::black_box(self.0); } }
pub fn go_panic(value: u8) -> ! { panic!("{value}") }
pub fn shared() { go_panic(1) }
"""


def compiled(source: str) -> dict[Drop, set[str]]:
    with tempfile.TemporaryDirectory() as folder:
        mir = Path(folder) / "sample.mir"
        subprocess.run(
            [*RUSTC, f"--emit=mir={mir}", "-"],
            input=source,
            text=True,
            check=True,
        )
        return held(mir.read_text(encoding="utf-8"))


def added(linux: str, windows: str) -> set[Drop]:
    return only_on_windows(compiled(SHARED + windows), compiled(SHARED + linux))


class WindowsFrames(unittest.TestCase):
    def test_a_function_that_panics_through_another_is_found(self) -> None:
        self.assertEqual(
            added("", "pub fn waits(lock: Guard) { shared() }"),
            {Drop("waits", "Guard")},
        )

    def test_a_function_that_a_fault_can_leave_is_found(self) -> None:
        self.assertEqual(
            added("", "pub unsafe fn reads(lock: Guard, at: *const u8) -> u8 { *at }"),
            {Drop("reads", "Guard")},
        )

    def test_a_shared_function_that_calls_into_windows_is_found(self) -> None:
        self.assertEqual(
            added(
                "fn linux() {} pub fn waits(lock: Guard) { linux() }",
                "fn windows() {} pub fn waits(lock: Guard) { windows() }",
            ),
            {Drop("waits", "Guard")},
        )

    def test_a_function_both_systems_have_is_not(self) -> None:
        waits = "pub fn waits(lock: Guard) { shared() }"
        self.assertEqual(added(waits, waits), set())

    def test_a_function_that_holds_nothing_is_not(self) -> None:
        self.assertEqual(added("", "pub fn quiet(n: u8) { shared() }"), set())

    def test_the_list_neither_misses_a_function_nor_keeps_an_old_one(self) -> None:
        self.assertEqual(
            problems({Drop("new", "Guard")}, {Drop("old", "Guard")}),
            ["not known: new\tGuard", "no longer there: old\tGuard"],
        )


if __name__ == "__main__":
    unittest.main()
