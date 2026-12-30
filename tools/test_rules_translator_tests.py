import os
import pathlib
import re
import subprocess
import tempfile
import unittest

SCRIPT = pathlib.Path(__file__).resolve().parent / "rules_translator_tests.sh"
GROUPS = {
    "builds": [
        "TestAReplacedFmtLeavesSharedCratesWhole",
        "TestAnEditedProgramGetsBackWhatWasLeftOut",
        "TestCargoTestDoesWhatGoTestDoes",
        "TestTheSmallestRuntimeHasNothingUnused",
        "TestTheTestedPackageIsWrittenOnce",
    ],
    "folders": [
        "TestAMovedOutputBuildsAlone",
        "TestFoldersNamedAlike",
        "TestProjectsCanShareATargetFolder",
    ],
    "small": [
        "TestPlainIntegersDoWhatGoDoes",
        "TestPlainProgramsDoWhatGoDoes",
    ],
}
BUILDS = [name for group in GROUPS.values() for name in group]
REST = [f"TestNumber{i}" for i in range(11)]
GO = r"""#!/usr/bin/env bash
case "$1 $2" in
    "env GOEXE") ;;
    "test -c") cp "$TRANSLATOR_TESTS" "$4" ;;
    *) echo "go $*" >> "$RAN" ;;
esac
"""
TESTS = r"""#!/usr/bin/env bash
if [[ "$1" == -test.list ]]; then
    printf '%s\n' $LISTED
    exit
fi
[[ "$PWD" == */cmd/go2rust ]] || exit 1
echo "${@: -1}" >> "$RAN"
[[ -z "$FAILS" || ! "$FAILS" =~ ${@: -1} ]]
"""


def translator_tests(
    group: str, listed: list[str], fails: str = "", jobs: str | None = None
) -> tuple[subprocess.CompletedProcess[str], list[str], list[str]]:
    with tempfile.TemporaryDirectory() as folder:
        work = pathlib.Path(folder)
        for name, text in (("go", GO), ("tests", TESTS)):
            (work / name).write_text(text, encoding="utf-8", newline="\n")
            (work / name).chmod(0o755)
        ran = work / "ran"
        ran.touch()
        inherited = {k: v for k, v in os.environ.items() if k != "RULES_JOBS"}
        done = subprocess.run(
            ["bash", str(SCRIPT), group],
            env=inherited
            | ({} if jobs is None else {"RULES_JOBS": jobs})
            | {
                "PATH": f"{work}{os.pathsep}{os.environ['PATH']}",
                "TRANSLATOR_TESTS": str(work / "tests"),
                "LISTED": " ".join(listed),
                "RAN": str(ran),
                "FAILS": fails,
            },
            capture_output=True,
            encoding="utf-8",
            check=False,
        )
        lines = ran.read_text(encoding="utf-8").splitlines()
    packages = [line for line in lines if line.startswith("go ")]
    parts = [line for line in lines if not line.startswith("go ")]
    return done, packages, parts


def tests_in(parts: list[str]) -> list[str]:
    return sorted(name for part in parts for name in re.findall(r"\w+", part))


@unittest.skipIf(os.name == "nt", "the stand-in for go is a shell script")
class TranslatorTests(unittest.TestCase):
    def test_the_groups_run_every_test_once(self) -> None:
        done, packages, parts = translator_tests("rest", BUILDS + REST)
        self.assertEqual(done.returncode, 0, done.stderr)
        self.assertEqual(
            packages, ["go test -timeout 20m ./rules ./facts ./order ./plain ./prints"]
        )
        self.assertEqual(len(parts), 2)
        self.assertIn("part0 took", done.stdout)
        if os.uname().sysname in ("Darwin", "Linux"):
            self.assertEqual(done.stdout.lower().count("maximum resident"), 3)
        self.assertEqual(tests_in(parts), sorted(REST))
        for group, names in GROUPS.items():
            with self.subTest(group):
                done, packages, parts = translator_tests(group, BUILDS + REST)
                self.assertEqual(done.returncode, 0, done.stderr)
                self.assertEqual(packages, [])
                self.assertEqual(tests_in(parts), sorted(names))

    def test_the_number_of_parts_is_rules_jobs(self) -> None:
        for jobs in range(1, 6):
            with self.subTest(jobs):
                done, _, parts = translator_tests("rest", BUILDS + REST, jobs=str(jobs))
                self.assertEqual(done.returncode, 0, done.stderr)
                self.assertEqual(len(parts), jobs)
                self.assertEqual(tests_in(parts), sorted(REST))
        for jobs in ("0", "many"):
            with self.subTest(jobs):
                done, _, parts = translator_tests("rest", BUILDS + REST, jobs=jobs)
                self.assertEqual(done.returncode, 2)
                self.assertEqual(parts, [])

    def test_a_failure_in_any_part_fails_the_group(self) -> None:
        for name in REST:
            with self.subTest(name):
                done, _, parts = translator_tests("rest", BUILDS + REST, fails=name)
                self.assertEqual(done.returncode, 1)
                self.assertEqual(tests_in(parts), sorted(REST))

    def test_a_listed_test_that_is_gone_fails(self) -> None:
        done, _, parts = translator_tests("builds", BUILDS[1:] + REST)
        self.assertEqual(done.returncode, 1)
        self.assertIn(f"lists {len(BUILDS)} tests", done.stderr)
        self.assertEqual(parts, [])


if __name__ == "__main__":
    unittest.main()
