import pathlib
import re
import unittest

import mac_checks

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
        self.assertIn("rustup update stable", action.read_text(encoding="utf-8"))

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


BARE_DOWNLOAD = re.compile(
    r"(?<!tools/retry\.sh )(?:sudo )?\b(?:curl|wget|docker pull|go mod download)(?:\s|$)"
    r"|(?<!tools/retry\.sh )go run \./tools/newest-go\)"
    r"|actions/setup-go@"
)
GO_SETUP = pathlib.Path("actions", "go-setup", "action.yml")
OWN_DOWNLOADS = {"gate.yml"}


def bare_downloads(text: str) -> list[str]:
    return [
        line.strip()
        for line in text.splitlines()
        if BARE_DOWNLOAD.search(line.replace("tools/retry.sh sudo ", "tools/retry.sh "))
    ]


class Downloads(unittest.TestCase):
    def test_every_download_is_tried_again(self) -> None:
        github = WORKFLOWS.parent
        tools = github.parent / "tools"
        files = [*github.rglob("*.yml"), *tools.glob("*.sh")]
        found = {}
        for file in files:
            if file.name in OWN_DOWNLOADS:
                continue
            bare = bare_downloads(file.read_text(encoding="utf-8"))
            if file == github / GO_SETUP:
                bare.remove("- uses: actions/setup-go@v5")
            if bare:
                found[file.name] = bare
        self.assertEqual(found, {})

    def test_finds_a_download_tried_once(self) -> None:
        for command in (
            "curl -fsSL https://go.dev",
            'docker pull "$image"',
            "sudo docker pull -q x",
            "go mod download",
        ):
            with self.subTest(command):
                self.assertEqual(
                    bare_downloads(f"  run: {command}\n"), [f"run: {command}"]
                )
                self.assertEqual(
                    bare_downloads(f"  run: tools/retry.sh {command}\n"), []
                )


def fixtures_named(text: str) -> set[str]:
    named = set()
    for variables in re.findall(r"tools/rules_fixtures\.sh ((?:\$\w+ ?)+)", text):
        for variable in re.findall(r"\w+", variables):
            for listed in re.findall(rf'^ +{variable}="([^"]*)"$', text, re.MULTILINE):
                named.update(listed.split())
    for listed in re.findall(
        r"tools/rules_fixtures\.sh\n((?:          [\w/]+\n)+)", text
    ):
        named.update(listed.split())
    return named


class TranslatorTests(unittest.TestCase):
    def test_macs_translate_the_translator_only_in_the_daily_fixtures(self) -> None:
        text = (WORKFLOWS / "rules-mac.yml").read_text(encoding="utf-8")
        job = text.split("\n  selfhost:\n", 1)[1]
        self.assertIn("runs-on: ubuntu-latest\n", job)
        self.assertIn("run: tools/rules_selfhost.sh", job)
        self.assertNotIn("RULES_TARGETS", job)
        fixtures = (WORKFLOWS / "fixtures.yml").read_text(encoding="utf-8")
        shards = fixtures.split("\n  fixtures:\n", 1)[1]
        self.assertIn("run: tools/rules_selfhost.sh", shards)

    def test_the_check_on_itself_builds_an_optimized_debug_translator(self) -> None:
        script = (WORKFLOWS.parent.parent / "tools/rules_selfhost.sh").read_text(
            encoding="utf-8"
        )
        build = re.search(
            r"CARGO_PROFILE_DEV_OPT_LEVEL=1 .*cargo build -q (.*)", script
        )
        self.assertIsNotNone(build)
        self.assertNotIn("--release", build[1])

    def test_the_mac_run_is_daily(self) -> None:
        text = (WORKFLOWS / "rules-mac.yml").read_text(encoding="utf-8")
        events, rest = text.split("\non:\n", 1)[1].split("\nconcurrency:\n", 1)
        self.assertEqual(
            re.findall(r"(?m)^  (\w+):", events),
            ["schedule", "pull_request", "workflow_dispatch"],
        )
        self.assertRegex(events, r'- cron: "[0-9]+ [0-9]+ [*] [*] [*]"\n')
        rule = rest.split("\n\n", 1)[0]
        self.assertIn("|| github.ref }}\n", rule)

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


class Macs(unittest.TestCase):
    def workflows(self) -> dict[str, str]:
        texts = {f.name: f.read_text(encoding="utf-8") for f in WORKFLOWS.glob("*.yml")}
        found = {name: text for name, text in texts.items() if "macos-" in text}
        self.assertGreater(len(found), 2)
        return found

    def judged(self) -> dict[str, str]:
        found = self.workflows()
        trial = found.pop("trial.yml")
        self.assertIn("\non:\n  workflow_dispatch:\n", trial)
        self.assertNotIn("mac-verdict", trial)
        return found

    def test_no_push_asks_for_a_mac(self) -> None:
        for name, text in self.workflows().items():
            with self.subTest(name):
                events = text.split("\non:\n", 1)[1].split("\n\n", 1)[0]
                self.assertNotRegex(events, r"(?m)^  push")

    def test_a_newer_run_replaces_the_older_except_on_master(self) -> None:
        for name, text in self.workflows().items():
            with self.subTest(name):
                rule = text.split("\nconcurrency:\n", 1)[1].split("\n\n", 1)[0]
                self.assertRegex(rule, r"github\.workflow }}-\$\{\{.*github\.ref }}")
                self.assertIn(
                    "  cancel-in-progress: ${{ github.ref != 'refs/heads/master' }}",
                    rule,
                )

    def test_the_verdict_waits_for_every_other_job(self) -> None:
        for name, text in self.judged().items():
            with self.subTest(name):
                jobs = re.findall(r"(?m)^  ([\w-]+):\n", text.split("\njobs:\n", 1)[1])
                verdict = text.split("\n  verdict:\n", 1)[1]
                needed = re.match(r"    needs: \[(.+)\]\n", verdict)
                self.assertIsNotNone(needed)
                self.assertEqual([*needed[1].split(", "), "verdict"], jobs)
                self.assertIn("    if: ${{ !cancelled() }}\n", verdict)
                self.assertIn("- uses: ./.github/actions/mac-verdict\n", verdict)

    def test_each_kind_of_run_has_a_status_of_its_own(self) -> None:
        part = r"mac-verdict\n        with:\n          part: (.+)\n"
        text = (WORKFLOWS / "mac-fixtures.yml").read_text(encoding="utf-8")
        self.assertEqual(
            re.findall(part, text), re.findall(r"(?m)^ +profile: (\$.+)$", text)
        )
        text = (WORKFLOWS / "rules-mac.yml").read_text(encoding="utf-8")
        self.assertRegex(text, part.replace("(.+)", r".*inputs\.every-intel-fixture.*"))

    def test_a_mac_job_leaves_the_result_to_the_verdict(self) -> None:
        for name, systems in (
            ("rules-mac.yml", ["true"] * 4),
            ("fixtures.yml", ["${{ startsWith(inputs.os, 'macos') }}"]),
        ):
            with self.subTest(name):
                text = (WORKFLOWS / name).read_text(encoding="utf-8")
                self.assertEqual(
                    re.findall(r"(?m)^    continue-on-error: (.+)$", text), systems
                )
        text = (WORKFLOWS / "rules-mac.yml").read_text(encoding="utf-8")
        on_a_mac = re.findall(
            r"(?m)^    runs-on: (?:macos-.+|\$\{\{ matrix\.os \}\})\n(.+)$", text
        )
        self.assertEqual(on_a_mac, ["    continue-on-error: true"] * 4)

    def test_what_stays_off_the_mac_here_runs_daily_on_githubs(self) -> None:
        heavy = mac_checks.fixtures(heavy=True)
        self.assertIn("fifty_thousand_waiting_goroutines", heavy)
        self.assertEqual(set(heavy) & set(mac_checks.fixtures(heavy=False)), set())
        hosted = {
            name for kind in ("dev", "release") for name in mac_checks.only_hosted(kind)
        }
        self.assertEqual(hosted - set(heavy), set())
        text = (WORKFLOWS / "rules-mac.yml").read_text(encoding="utf-8")
        self.assertIn("names=$(python3 tools/mac_checks.py list heavy)\n", text)
        self.assertIn("for profile in dev release; do\n", text)

    def test_intel_macs_run_every_fixture_only_by_hand(self) -> None:
        text = (WORKFLOWS / "rules-mac.yml").read_text(encoding="utf-8")
        job = text.split("\n  intel:\n", 1)[1].split("\n\n", 1)[0]
        self.assertIn("    if: ${{ inputs.every-intel-fixture }}\n", job)
        self.assertIn("        built: [dev, release]\n", job)
        self.assertIn('      shards: "[0, 1, 2]"\n', job)

    def test_heavy_checks_stay_off_the_mac_here(self) -> None:
        self.assertIn(
            "thousands_of_goroutines_wait_at_once",
            mac_checks.only_hosted("release"),
        )
        source = (WORKFLOWS.parent.parent / "rt/tests/runtime.rs").read_text(
            encoding="utf-8"
        )
        self.assertIn("many_stacks", mac_checks.only_hosted("runtime"))
        for name in mac_checks.only_hosted("runtime"):
            self.assertIn(f'("{name}", ', source)


class Nightly(unittest.TestCase):
    def test_every_check_that_no_push_runs_is_there(self) -> None:
        text = (WORKFLOWS / "rules-daily.yml").read_text(encoding="utf-8")
        self.assertIn("\non:\n  schedule:\n", text)
        for check in (
            "own-library: true",
            "profile: release",
            "python3 tools/changed_rust.py",
            "python3 tools/go_language_tests.py",
            "python3 tools/moving_goroutines.py",
            "python3 tools/rules_lines.py --without-flags",
            "random-cases: true",
            "run: cd rt && cargo test --release",
            "run: GOOS=windows GOARCH=amd64 go vet -p 2 ./tools/fresh-crates",
            "run: go run ./tools/fresh-crates",
            "run: go run ./tools/go-truth",
            "run: go run ./tools/program-size -build",
            "run: go run ./tools/speed",
            "run: tools/processor_limits.sh",
            "skipped-drops: true",
        ):
            with self.subTest(check):
                self.assertIn(check, text)

    def test_no_nightly_check_needs_a_mac(self) -> None:
        text = (WORKFLOWS / "rules-daily.yml").read_text(encoding="utf-8")
        self.assertNotIn("macos", text)
        self.assertNotIn("continue-on-error", text)
        text = (WORKFLOWS / "rules-mac.yml").read_text(encoding="utf-8")
        self.assertIn("run: python3 tools/go_language_tests.py\n", text)
        self.assertIn("python3 tools/moving_goroutines.py", text)

    def test_moving_goroutines_takes_its_part_of_the_fixtures_by_date(self) -> None:
        for name in ("rules-daily.yml", "rules-mac.yml"):
            with self.subTest(name):
                text = (WORKFLOWS / name).read_text(encoding="utf-8")
                self.assertIn('--part "$(($(date +%s) / 86400 % 14))/14"', text)

    def test_a_changed_fixture_is_compared_with_go(self) -> None:
        text = (WORKFLOWS / "rules.yml").read_text(encoding="utf-8")
        self.assertIn("run: go run ./tools/go-truth\n", text)
        lists = re.findall(r"paths:\n((?: +- .+\n)+)", text)
        self.assertEqual(len(lists), 2)
        for listed in lists:
            for path in (
                "tests/**",
                "cmd/go2rust/**",
                "tools/go-truth/**",
                "tools/internal/host/**",
                "go.mod",
            ):
                self.assertIn(f'"{path}"', listed)

    def test_windows_runs_everything_twice_a_week(self) -> None:
        for name in ("windows-fixtures.yml", "windows-portable.yml"):
            with self.subTest(name):
                text = (WORKFLOWS / name).read_text(encoding="utf-8")
                self.assertRegex(text, r'- cron: "[0-9]+ [0-9]+ [*] [*] 1,4"\n')


class Fixtures(unittest.TestCase):
    def test_one_apple_silicon_shard_every_day(self) -> None:
        text = (WORKFLOWS / "mac-fixtures.yml").read_text(encoding="utf-8")
        days = re.findall(r'cron: "[0-9]+ [0-9]+ [*] [*] ([0-6,]+)"', text)
        self.assertEqual(sorted(",".join(days).split(",")), list("0123456"))
        self.assertIn('shards: "[0]"', text)
        self.assertIn("selfhost: true", text)

    def test_every_fixture_a_workflow_names_is_there(self) -> None:
        named = {
            name: ["mac_checks.txt"]
            for kind in ("dev", "release")
            for name in mac_checks.checks(kind)
        }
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

    def test_finds_names_in_lists_and_variables(self) -> None:
        text = (
            "          tools/rules_fixtures.sh\n          worker_pools\n      - run: x\n"
            '          both="hello_world new_of_a_value"\n'
            "          tools/rules_fixtures.sh $both || failed=1\n"
        )
        self.assertEqual(
            fixtures_named(text), {"worker_pools", "hello_world", "new_of_a_value"}
        )


if __name__ == "__main__":
    unittest.main()
