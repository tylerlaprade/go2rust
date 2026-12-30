import pathlib
import re
import unittest

WORKFLOWS = pathlib.Path(__file__).resolve().parent.parent / ".github" / "workflows"
SETUP = "uses: ./.github/actions/rules-setup"
SUCCEEDED = "steps.setup.outcome == 'success'"


def ungated(text: str) -> list[int]:
    found = []
    after_setup = False
    for number, line in enumerate(text.splitlines(), 1):
        if re.match(r"  \S.*:\s*$", line):
            after_setup = False
        elif SETUP in line:
            after_setup = True
        elif (
            after_setup
            and re.match(r"(      - |        )if: ", line)
            and re.search(r"cancelled\(\)|failure\(\)|always\(\)", line)
            and SUCCEEDED not in line
        ):
            found.append(number)
    return found


class Setup(unittest.TestCase):
    def test_steps_wait_for_setup(self) -> None:
        workflows = sorted(WORKFLOWS.glob("*.yml"))
        self.assertTrue(workflows)
        for workflow in workflows:
            with self.subTest(workflow.name):
                text = workflow.read_text(encoding="utf-8")
                self.assertEqual(ungated(text), [])
                self.assertEqual(
                    text.count(SETUP), text.count(SETUP + "\n        id: setup\n")
                )

    def test_programs_are_built_with_the_newest_rust(self) -> None:
        action = WORKFLOWS.parent / "actions" / "rules-setup" / "action.yml"
        for file in (action, WORKFLOWS / "old-translator.yml"):
            with self.subTest(file.name):
                self.assertIn("rustup update stable", file.read_text(encoding="utf-8"))

    def test_finds_a_step_that_runs_after_failed_setup(self) -> None:
        job = (
            "  job:\n    steps:\n      - "
            + SETUP
            + "\n      - run: x\n        if: ${{ !cancelled() }}\n"
        )
        self.assertEqual(ungated(job), [5])
        self.assertEqual(
            ungated(
                job
                + "  next:\n    steps:\n      - run: x\n        if: ${{ !cancelled() }}\n"
            ),
            [5],
        )


def fixtures_named(text: str) -> set[str]:
    named = set(re.findall(r"\bXFAIL/\w+", text))
    for listed in re.findall(
        r"tools/rules_fixtures\.sh\n((?:          [\w/]+\n)+)", text
    ):
        named.update(listed.split())
    return named


class TranslatorTests(unittest.TestCase):
    def test_only_manual_branches_use_linux_for_mac_self_translation(self) -> None:
        text = (WORKFLOWS / "rules-mac.yml").read_text(encoding="utf-8")
        job = text.split("\n  selfhost:\n", 1)[1]
        self.assertIn(
            "github.event_name == 'workflow_dispatch' && github.ref_type == 'branch' "
            "&& github.ref != 'refs/heads/master' && 'ubuntu-latest' || 'macos-latest'",
            job,
        )
        self.assertIn("runs-on: ${{ matrix.os }}", job)
        self.assertIn("run: tools/rules_selfhost.sh", job)
        self.assertNotIn("RULES_TARGETS", job)

    def test_the_mac_run_is_daily_and_a_newer_one_replaces_it(self) -> None:
        text = (WORKFLOWS / "rules-mac.yml").read_text(encoding="utf-8")
        events, rest = text.split("\non:\n", 1)[1].split("\nconcurrency:\n", 1)
        self.assertEqual(
            re.findall(r"(?m)^  (\w+):", events),
            ["schedule", "pull_request", "workflow_dispatch"],
        )
        self.assertRegex(events, r'- cron: "[0-9]+ [0-9]+ [*] [*] [*]"\n')
        rule = rest.split("\n\n", 1)[0]
        self.assertIn("|| github.ref }}\n", rule)
        self.assertIn("  cancel-in-progress: true", rule)

    def test_every_workflow_runs_all_of_them(self) -> None:
        for name, times in (
            ("newest-go.yml", 1),
            ("rules.yml", 2),
        ):
            with self.subTest(name):
                text = (WORKFLOWS / name).read_text(encoding="utf-8")
                groups = re.findall(
                    r"run: tools/rules_translator_tests\.sh (\w+)\n", text
                )
                self.assertEqual(
                    sorted(groups),
                    sorted(["builds", "folders", "small", "rest"] * times),
                )

    def test_each_mac_runs_all_of_them_and_the_trimmed_library(self) -> None:
        text = (WORKFLOWS / "rules-mac.yml").read_text(encoding="utf-8")
        jobs = re.split(r"(?m)^  (?=[\w-]+:\n)", text.split("\njobs:\n", 1)[1])
        ran: dict[str, list[str]] = {"macos-latest": [], "macos-15-intel": []}
        for job in jobs:
            for system, steps in ran.items():
                if system not in job:
                    continue
                for step in job.split("      - ")[1:]:
                    condition = re.search(r"matrix\.os == '([\w-]+)'", step)
                    if condition and condition[1] != system:
                        continue
                    steps.extend(
                        re.findall(r"rules_translator_tests\.sh (\w+)\n", step)
                    )
                    steps.extend(re.findall(r"tools/(own_library)_fixtures\.txt", step))
        for system, steps in ran.items():
            with self.subTest(system):
                self.assertEqual(
                    sorted(steps), ["builds", "folders", "own_library", "rest", "small"]
                )


class Fixtures(unittest.TestCase):
    def test_one_apple_silicon_shard_every_day(self) -> None:
        text = (WORKFLOWS / "mac-fixtures.yml").read_text(encoding="utf-8")
        days = re.findall(r'cron: "[0-9]+ [0-9]+ [*] [*] ([0-6,]+)"', text)
        self.assertEqual(sorted(",".join(days).split(",")), list("0123456"))
        self.assertIn('shards: "[0]"', text)
        self.assertIn("selfhost: true", text)

    def test_scheduled_runs_retry_when_github_has_no_mac(self) -> None:
        text = (WORKFLOWS / "retry-mac-fixtures.yml").read_text(encoding="utf-8")
        self.assertIn("workflows: [Mac fixtures, Translator daily]\n", text)
        for file, name in (
            ("mac-fixtures.yml", "Mac fixtures"),
            ("rules-daily.yml", "Translator daily"),
        ):
            with self.subTest(file):
                named = (WORKFLOWS / file).read_text(encoding="utf-8")
                self.assertTrue(named.startswith(f"name: {name}\n"))

    def test_every_fixture_a_workflow_names_is_there(self) -> None:
        named = {}
        for workflow in WORKFLOWS.glob("*.yml"):
            for fixture in fixtures_named(workflow.read_text(encoding="utf-8")):
                named.setdefault(fixture, []).append(workflow.name)
        self.assertGreater(len(named), 50)
        tests = WORKFLOWS.parent.parent / "tests"
        missing = {
            name: files
            for name, files in named.items()
            if not (tests / name / "main.go").exists()
        }
        self.assertEqual(missing, {})

    def test_finds_plain_names_and_known_failures(self) -> None:
        text = "          tools/rules_fixtures.sh\n          worker_pools\n          XFAIL/new_of_a_value\n      - run: x\n"
        self.assertEqual(fixtures_named(text), {"worker_pools", "XFAIL/new_of_a_value"})


if __name__ == "__main__":
    unittest.main()
