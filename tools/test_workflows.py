import pathlib
import re
import unittest

WORKFLOWS = pathlib.Path(__file__).resolve().parent.parent / ".github" / "workflows"
SETUP = "uses: ./.github/actions/rules-setup"
SUCCEEDED = "steps.setup.outcome == 'success'"


def ungated(text):
    found = []
    after_setup = False
    for number, line in enumerate(text.splitlines(), 1):
        if re.match(r"  \S.*:\s*$", line):
            after_setup = False
        elif SETUP in line:
            after_setup = True
        elif after_setup and re.match(r"(      - |        )if: ", line):
            if re.search(r"cancelled\(\)|failure\(\)|always\(\)", line) and SUCCEEDED not in line:
                found.append(number)
    return found


class Setup(unittest.TestCase):
    def test_steps_wait_for_setup(self):
        workflows = sorted(WORKFLOWS.glob("*.yml"))
        self.assertTrue(workflows)
        for workflow in workflows:
            with self.subTest(workflow.name):
                text = workflow.read_text(encoding="utf-8")
                self.assertEqual(ungated(text), [])
                self.assertEqual(text.count(SETUP), text.count(SETUP + "\n        id: setup\n"))

    def test_finds_a_step_that_runs_after_failed_setup(self):
        job = "  job:\n    steps:\n      - " + SETUP + "\n      - run: x\n        if: ${{ !cancelled() }}\n"
        self.assertEqual(ungated(job), [5])
        self.assertEqual(ungated(job + "  next:\n    steps:\n      - run: x\n        if: ${{ !cancelled() }}\n"), [5])


if __name__ == "__main__":
    unittest.main()
