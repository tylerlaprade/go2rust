import unittest

from go_language_tests import known, problems

LISTED = known("a.go\texit\tissue 1\nb.go\texit/ok\tthe collector\n")


class Problems(unittest.TestCase):
    def test_every_listed_outcome_passes(self) -> None:
        for b in ("exit", "ok"):
            outcomes = {"a.go": "exit", "b.go": b, "c.go": "ok", "d.go": "skipped"}
            self.assertEqual(problems(outcomes, LISTED), [])

    def test_an_unlisted_failure_is_a_problem(self) -> None:
        self.assertEqual(
            problems({"c.go": "exit"}, LISTED), ["c.go should be ok: exit"]
        )

    def test_a_listed_failure_that_passes_is_a_problem(self) -> None:
        self.assertEqual(problems({"a.go": "ok"}, LISTED), ["a.go should be exit: ok"])

    def test_another_failure_of_a_listed_program_is_a_problem(self) -> None:
        self.assertEqual(
            problems({"b.go": "build"}, LISTED), ["b.go should be exit/ok: build"]
        )

    def test_a_listed_program_that_go_builds_elsewhere_passes(self) -> None:
        outcomes = {"a.go": "elsewhere", "c.go": "elsewhere"}
        self.assertEqual(problems(outcomes, LISTED), [])

    def test_a_listed_program_that_cannot_be_compared_is_a_problem(self) -> None:
        self.assertEqual(
            problems({"a.go": "skipped"}, LISTED),
            ["a.go is listed, but it can't be compared with Go"],
        )


if __name__ == "__main__":
    unittest.main()
