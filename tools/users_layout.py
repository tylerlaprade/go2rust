import argparse
import json
import shutil
import subprocess
import sys
import tempfile
import tomllib
from collections.abc import Collection, Iterable
from dataclasses import dataclass, field
from difflib import unified_diff
from pathlib import Path, PurePath

REPO = Path(__file__).resolve().parent.parent
TESTS = REPO / "tests"
LISTS = REPO / "tools" / "users_layout"
POPULAR_MODULES = "modules"
SMALL = (
    "XFAIL/linkname_with_other_types",
    "XFAIL/packages_of_another_module_start_in_go_s_order",
    "XFAIL/packages_start_in_go_s_order",
    "XFAIL/panic_any_cross_package",
    "XFAIL/type_arguments_named_by_import_path",
    "XFAIL/types_of_packages_named_alike",
    "XFAIL/unnamed_types_hold_types_with_files_per_system",
    "XFAIL/unnamed_types_shared_by_packages",
)
FOLDERS = {"dev": "debug", "release": "release"}
LONGEST_RUN = 120
MOST_SHOWN = 20


@dataclass
class Found:
    built: set[str] = field(default_factory=set)
    broken: dict[str, str] = field(default_factory=dict)
    used: set[str] = field(default_factory=set)

    def breaks(self, name: str, why: str) -> None:
        if name not in self.broken:
            print(f"{name}: {why}", flush=True)
        self.broken.setdefault(name, why)

    def untried(self) -> set[str]:
        return self.used - self.built - self.broken.keys()


def named(manifest: PurePath, out: PurePath, project: str) -> str:
    match manifest.parent.relative_to(out).parts:
        case ("vendor", "go", "std", *package) | ("vendor", *package):
            return "/".join(package)
        case folder:
            return "/".join([project, *folder])


def checked(
    messages: Iterable[str], out: PurePath, project: str
) -> tuple[set[str], dict[str, str]]:
    built: set[str] = set()
    broken: dict[str, str] = {}
    for line in messages:
        message = json.loads(line)
        if message["reason"] not in ("compiler-artifact", "compiler-message"):
            continue
        manifest = type(out)(message["manifest_path"])
        if not manifest.is_relative_to(out):
            continue
        name = named(manifest, out, project)
        if message["reason"] == "compiler-artifact":
            if message["target"]["kind"] != ["custom-build"]:
                built.add(name)
        elif message["message"]["level"] == "error":
            broken.setdefault(name, f"doesn't build: {message['message']['message']}")
    return built - broken.keys(), broken


def problems(listed: set[str], found: Found, *, every_program: bool) -> list[str]:
    said = [
        f"{name}: {why}"
        for name, why in sorted(found.broken.items())
        if name not in listed
    ]
    for name in sorted(listed):
        if name in found.built and name not in found.broken:
            said.append(f"{name} works now: take it off the list")
        elif every_program and name not in found.used:
            said.append(f"{name} is listed, but no program uses it")
    if not found.built:
        said.append("nothing was built")
    return said


def differences(want: str, got: str) -> str:
    lines = unified_diff(
        want.splitlines(), got.splitlines(), "Go", "Rust", lineterm="", n=1
    )
    return "\n".join(["prints something else", *list(lines)[:MOST_SHOWN]])


def printed(program: Path) -> str:
    with tempfile.TemporaryDirectory() as folder:
        try:
            ran = subprocess.run(
                [program],
                cwd=folder,
                check=False,
                stdin=subprocess.DEVNULL,
                stdout=subprocess.PIPE,
                timeout=LONGEST_RUN,
            )
        except subprocess.TimeoutExpired:
            return f"still running after {LONGEST_RUN} seconds"
    return ran.stdout.decode("utf-8", "replace") + f"exit status {ran.returncode}\n"


def output(command: list[str | Path], where: Path) -> str:
    return subprocess.run(
        command, cwd=where, check=True, text=True, stdout=subprocess.PIPE
    ).stdout


def commands_of(module: Path) -> list[Path]:
    listing = '{{if eq .Name "main"}}{{.Dir}}{{end}}'
    said = output(["go", "list", "-f", listing, "./..."], module)
    return [
        Path(folder).resolve().relative_to(module.resolve())
        for folder in said.splitlines()
        if folder
    ]


def go_env(name: str) -> str:
    return output(["go", "env", name], REPO).strip()


@dataclass
class Check:
    work: Path
    target: str
    keep: bool

    def __post_init__(self) -> None:
        self.suffix = go_env("GOEXE")
        self.go2rust = self.work / f"go2rust{self.suffix}"
        command = ["go", "build", "-o", self.go2rust, "./cmd/go2rust"]
        subprocess.run(command, cwd=REPO, check=True)

    def project(self, project: str, found: Found) -> None:
        out = self.work / "translated" / project
        only = ["-targets", self.target] if project == POPULAR_MODULES else []
        found.used.add(project)
        said = subprocess.run([self.go2rust, *only, TESTS / project, out], check=False)
        if said.returncode != 0:
            found.breaks(project, "the translator stops")
            return
        found.used |= {
            named(manifest, out, project) for manifest in out.rglob("Cargo.toml")
        }
        for profile in ["dev"] if project == POPULAR_MODULES else FOLDERS:
            self.built(project, out, profile, found)
        if not self.keep:
            shutil.rmtree(out)

    def built(self, project: str, out: Path, profile: str, found: Found) -> None:
        said = subprocess.run(
            [
                "cargo",
                "build",
                "-q",
                "--keep-going",
                "--message-format=json",
                "--profile",
                profile,
            ],
            cwd=out,
            check=False,
            text=True,
            encoding="utf-8",
            stdout=subprocess.PIPE,
        )
        built, broken = checked(said.stdout.splitlines(), out, project)
        for name, why in broken.items():
            found.breaks(name, why)
        if said.returncode != 0 and not broken:
            found.breaks(project, "cargo fails without naming a package")
        commands = {
            named(out / command / "Cargo.toml", out, project): command
            for command in commands_of(TESTS / project)
        }
        found.built |= built - commands.keys()
        for name, command in commands.items():
            if name in built:
                self.ran(
                    name, project, command, out / "target" / FOLDERS[profile], found
                )

    def ran(
        self, name: str, project: str, command: Path, programs: Path, found: Found
    ) -> None:
        manifest = self.work / "translated" / project / command / "Cargo.toml"
        rust = tomllib.loads(manifest.read_text(encoding="utf-8"))["package"]["name"]
        go = self.work / "go" / f"{rust}{self.suffix}"
        output(["go", "build", "-o", go, f"./{command.as_posix()}"], TESTS / project)
        want, got = printed(go), printed(programs / f"{rust}{self.suffix}")
        if want == got:
            found.built.add(name)
        else:
            found.breaks(name, f"{programs.name}: {differences(want, got)}")


def listed_for(target: str) -> set[str]:
    listing = LISTS / (target.replace("/", "-") + ".txt")
    return set(listing.read_text(encoding="utf-8").split())


def chosen(names: Collection[str]) -> list[str]:
    every = [*SMALL, POPULAR_MODULES]
    if unknown := set(names) - set(every):
        sys.exit(f"no such project: {', '.join(sorted(unknown))}")
    return sorted(names) or every


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("projects", nargs="*", help="folders of tests")
    parser.add_argument(
        "--small", action="store_true", help="leave the popular modules out"
    )
    parser.add_argument("--work", type=Path, help="a folder to keep the builds in")
    asked = parser.parse_args()
    names = list(SMALL) if asked.small else chosen(asked.projects)
    target = f"{go_env('GOOS')}/{go_env('GOARCH')}"
    listed = listed_for(target)
    found = Found()
    with tempfile.TemporaryDirectory() as folder:
        work = (asked.work or Path(folder)).resolve()
        check = Check(work, target, keep=asked.work is not None)
        for name in names:
            print(f"== {name}", flush=True)
            check.project(name, found)
    print(f"{target}: {len(found.built)} work, {len(found.broken)} don't")
    if untried := sorted(found.untried()):
        print(f"{len(untried)} not tried, for want of those: {', '.join(untried)}")
    said = problems(listed, found, every_program=names == chosen([]))
    print("\n".join(said))
    return 1 if said else 0


if __name__ == "__main__":
    sys.exit(main())
