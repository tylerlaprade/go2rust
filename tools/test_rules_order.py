import unittest
from contextlib import redirect_stdout
from io import StringIO
from subprocess import CompletedProcess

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
