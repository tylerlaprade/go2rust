import os
import pathlib
import re
import subprocess
import tempfile
import unittest

SCRIPT = pathlib.Path(__file__).resolve().parent / "rules_translator_tests.sh"
BUILDS = [
    "TestAMovedOutputBuildsAlone",
    "TestCargoTestDoesWhatGoTestDoes",
    "TestFoldersNamedAlike",
    "TestPlainIntegersDoWhatGoDoes",
    "TestPlainProgramsDoWhatGoDoes",
    "TestProjectsCanShareATargetFolder",
]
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
echo "${@: -1}" >> "$RAN"
[[ -z "$FAILS" || ! "$FAILS" =~ ${@: -1} ]]
"""


def translator_tests(
    half: str, listed: list[str], fails: str = ""
) -> tuple[subprocess.CompletedProcess[str], list[str], list[str]]:
    with tempfile.TemporaryDirectory() as folder:
        work = pathlib.Path(folder)
        for name, text in (("go", GO), ("tests", TESTS)):
            (work / name).write_text(text, encoding="utf-8", newline="\n")
            (work / name).chmod(0o755)
        ran = work / "ran"
        ran.touch()
        done = subprocess.run(
            ["bash", str(SCRIPT), half],
            env=os.environ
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
    def test_the_halves_run_every_test_once(self) -> None:
        done, packages, parts = translator_tests("rest", BUILDS + REST)
        self.assertEqual(done.returncode, 0, done.stderr)
        self.assertEqual(
            packages, ["go test -timeout 20m ./rules ./facts ./order ./plain"]
        )
        self.assertEqual(len(parts), 4)
        self.assertEqual(tests_in(parts), sorted(REST))
        done, packages, parts = translator_tests("builds", BUILDS + REST)
        self.assertEqual(done.returncode, 0, done.stderr)
        self.assertEqual(packages, [])
        self.assertEqual(tests_in(parts), sorted(BUILDS))

    def test_a_failure_in_any_part_fails_the_half(self) -> None:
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
