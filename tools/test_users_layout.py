from __future__ import annotations

import json
import unittest
from pathlib import PurePosixPath, PureWindowsPath

from users_layout import SMALL, TESTS, Found, checked, differences, named, problems

OUT = PurePosixPath("/work/out")
USED = {"fmt", "golang.org/x/sys/unix", "modules/grpc", "modules/zap"}


def message(reason: str, folder: str, level: str = "error", kind: str = "lib") -> str:
    return json.dumps(
        {
            "reason": reason,
            "manifest_path": str(OUT / folder / "Cargo.toml"),
            "target": {"kind": [kind]},
            "message": {"level": level, "message": "no such name"},
        }
    )


class UsersLayout(unittest.TestCase):
    def said(
        self, listed: set[str], broken: dict[str, str], *, every: bool = True
    ) -> list[str]:
        return problems(listed, Found({"fmt"}, broken, USED), every_program=every)

    def test_a_listed_failure_passes(self) -> None:
        self.assertEqual(self.said({"modules/zap"}, {"modules/zap": "differs"}), [])

    def test_a_new_failure_fails(self) -> None:
        broken = {"golang.org/x/sys/unix": "doesn't build", "modules/zap": "differs"}
        self.assertEqual(
            self.said({"modules/zap"}, broken), ["golang.org/x/sys/unix: doesn't build"]
        )

    def test_a_package_that_needs_a_broken_one_is_untried(self) -> None:
        found = Found({"fmt"}, {"golang.org/x/sys/unix": "doesn't build"}, USED)
        self.assertEqual(found.untried(), {"modules/grpc", "modules/zap"})

    def test_a_listed_package_that_works_fails(self) -> None:
        self.assertIn("works now", self.said({"fmt"}, {})[0])

    def test_a_listed_package_that_waits_stays_listed(self) -> None:
        self.assertEqual(self.said({"modules/grpc"}, {}), [])

    def test_a_listed_package_nothing_uses_fails_when_every_program_ran(self) -> None:
        self.assertEqual(len(self.said({"example.com/gone"}, {})), 1)
        self.assertEqual(self.said({"example.com/gone"}, {}, every=False), [])

    def test_a_check_that_built_nothing_fails(self) -> None:
        self.assertEqual(
            problems(set(), Found(), every_program=True), ["nothing was built"]
        )

    def test_a_package_is_named_by_its_folder(self) -> None:
        for folder, name in {
            ".": "modules",
            "zap": "modules/zap",
            "vendor/go/std/net/http": "net/http",
            "vendor/go/gort": "go/gort",
            "vendor/github.com/a/b": "github.com/a/b",
        }.items():
            self.assertEqual(named(OUT / folder / "Cargo.toml", OUT, "modules"), name)
        out = PureWindowsPath(r"C:\work\out")
        self.assertEqual(named(out / "a" / "util" / "Cargo.toml", out, "x"), "x/a/util")

    def test_cargo_names_what_it_built_and_what_it_could_not(self) -> None:
        elsewhere = json.dumps(
            {
                "reason": "compiler-artifact",
                "manifest_path": "/registry/libc/Cargo.toml",
            }
        )
        built, broken = checked(
            [
                message("compiler-artifact", "vendor/go/std/fmt"),
                message("compiler-message", "vendor/example.com/a", "warning"),
                message("compiler-artifact", "vendor/example.com/a"),
                message("compiler-message", "vendor/example.com/b"),
                message("compiler-artifact", "zap", kind="custom-build"),
                elsewhere,
                json.dumps({"reason": "build-finished", "success": False}),
            ],
            OUT,
            "modules",
        )
        self.assertEqual(built, {"fmt", "example.com/a"})
        self.assertEqual(broken, {"example.com/b": "doesn't build: no such name"})

    def test_a_difference_shows_both_lines(self) -> None:
        said = differences("a\nb\nexit status 0\n", "a\nc\nexit status 0\n")
        self.assertIn("-b\n+c", said)

    def test_every_project_is_there(self) -> None:
        self.assertEqual([p for p in SMALL if not (TESTS / p / "go.mod").exists()], [])


if __name__ == "__main__":
    unittest.main()
