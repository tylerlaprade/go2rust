from __future__ import annotations

import unittest

from skipped_drops import KNOWN, PLANTED, known, problems, seen

PLANT = f"gort\tgort::panic::return_from\t{PLANTED}\tone\n"
ENTRIES = f"*\t{PLANTED}\tplanted\n*\tbox\tmemory\nlocks\tguard\tlet go before\n"


class SkippedDrops(unittest.TestCase):
    def found(self, report: str, *, every: bool = False) -> list[str]:
        return problems(seen(report), known(ENTRIES), every=every)

    def test_an_empty_report_fails(self) -> None:
        self.assertNotEqual(self.found(""), [])

    def test_known_ones_pass(self) -> None:
        report = PLANT + "main\tmain::f\tbox\tone\ngort\tlocks\tguard\ttwo\n"
        self.assertEqual(self.found(report, every=True), [])

    def test_a_known_destructor_in_another_function_fails(self) -> None:
        self.assertEqual(len(self.found(PLANT + "gort\tother\tguard\tone\n")), 1)

    def test_what_translated_code_may_skip_the_runtime_may_not(self) -> None:
        entries = known(f"*\t{PLANTED}\tplanted\ntranslated code\tflush\tmoved\n")
        for crate, count in {"main": 0, "gort": 1, "core": 1, "std": 1}.items():
            report = seen(f"{PLANT}{crate}\t{crate}::f\tflush\tone\n")
            self.assertEqual(len(problems(report, entries, every=False)), count)

    def test_an_entry_for_a_library_function_is_no_excuse_elsewhere(self) -> None:
        entries = known(
            f"*\t{PLANTED}\tplanted\ntranslated code through once\tunlock\tended\n"
        )
        for frame, count in {
            "main::init through once": 0,
            "main::init through lock": 1,
            "main::init": 1,
        }.items():
            report = seen(f"{PLANT}main\t{frame}\tunlock\tone\n")
            self.assertEqual(len(problems(report, entries, every=False)), count)

    def test_an_entry_that_is_never_seen_fails(self) -> None:
        self.assertEqual(self.found(PLANT), [])
        self.assertEqual(len(self.found(PLANT, every=True)), len(["box", "guard"]))

    def test_the_list_gives_reasons(self) -> None:
        self.assertNotEqual(known(KNOWN.read_text(encoding="utf-8")), {})


if __name__ == "__main__":
    unittest.main()
