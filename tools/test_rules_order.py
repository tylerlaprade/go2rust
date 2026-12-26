import unittest
from contextlib import redirect_stdout
from io import StringIO
from pathlib import Path
from subprocess import CompletedProcess
from tempfile import TemporaryDirectory

import rules_order as order


class OrderTests(unittest.TestCase):
    def test_whole_output_matters(self) -> None:
        good = "say1 say2 => 12\npanic: <nil>\n"
        for bad in [
            good.replace("say1 say2", "say2 say1"),
            good.replace("12", "21"),
            good.replace("<nil>", "division by zero"),
            good + "extra",
            good + good,
            "",
        ]:
            with self.subTest(bad=bad):
                self.assertNotEqual(order.results(good), order.results(bad))

    def test_another_panic_is_one_go_gives_the_repaired_statement(self) -> None:
        divide = "runtime error: integer divide by zero\n"
        index = "runtime error: index out of range [5] with length 3\n"
        nil = "runtime error: invalid memory address or nil pointer dereference\n"
        cases = [
            ("plain", "np.n = s[five] / zero"),
            ("plain", "r = s[five]"),
            ("plain", "r = copy(np.s, s[two(st.n, st.n):])"),
        ]
        with TemporaryDirectory() as folder:
            both, one, call = order.panics_go_can_give(cases, Path(folder))
        self.assertLessEqual({divide, index, nil}, both)
        self.assertFalse({divide, index, nil} & one)
        self.assertIn(nil, call)

    def test_a_panic_never_stands_for_none(self) -> None:
        for go, rust, both in [
            ("say1 panic: a\n", "say1 panic: b\n", True),
            ("say1 panic: a\n", "say2 panic: b\n", False),
            ("say1 panic: a\n", "panic: b\n", False),
            ("panic: a\n", "panic: <nil>\n", False),
            ("panic: <nil>\n", "panic: b\n", False),
            ("panic: a\n", "not run", False),
            ("panic: a\n", "panic: ", False),
        ]:
            with self.subTest(go=go, rust=rust):
                self.assertEqual(order.both_panic_after_the_same(go, rust), both)

    def test_only_an_unreliable_go_runs_again(self) -> None:
        for settings, answers, right, runs in [
            ({}, ["", "never"], True, 1),
            ({}, ["wrong", ""], False, 1),
            ({"GO2RUST_NATIVE_GO": "unreliable"}, ["wrong", "wrong", ""], True, 3),
            ({"GO2RUST_NATIVE_GO": "unreliable"}, ["wrong"] * 9, False, 5),
        ]:
            with self.subTest(settings=settings, answers=answers):
                left = list(answers)

                def compare(left: list[str] = left) -> list[str]:
                    problem = left.pop(0)
                    return [problem] if problem else []

                with redirect_stdout(StringIO()) as shown:
                    self.assertEqual(order.matches_go("x", compare, settings), right)
                self.assertEqual(len(answers) - len(left), runs)
                self.assertEqual(shown.getvalue().count("  wrong"), runs - right)

    def test_a_failed_go_run_is_a_problem(self) -> None:
        for status, stderr, problems in [(0, "", 0), (4, "", 1), (0, "fatal", 1)]:
            with self.subTest(status=status, stderr=stderr):
                go = CompletedProcess(["go"], status, "", stderr)
                self.assertEqual(len(order.failure(go)), problems)

    def test_both_receive_paths(self) -> None:
        source = order.program(order.sample(None))
        self.assertIn("case s[", source)
        self.assertIn("st.c <- 7;", source)

    def test_seed_reproduces_statements(self) -> None:
        self.assertEqual(order.sample(5), order.sample(5))
        self.assertNotEqual(order.sample(5), order.sample(6))
        self.assertTrue(set(order.sample(5)) - set(order.sample(None)))
