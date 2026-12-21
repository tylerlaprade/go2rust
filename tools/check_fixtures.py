from __future__ import annotations

import re
import shlex
import subprocess
import sys

SOURCE = re.compile(r"tests/(XFAIL/|)([^/]+)/main\.go")
BEGIN = "# BEGIN GENERATED TESTS - DO NOT EDIT\n"
END = "# END GENERATED TESTS\n"


def check(tip: str) -> bool:
    listing = subprocess.check_output(
        ["git", "ls-tree", "-r", "--name-only", "-z", tip, "--", "tests", "tests.bats"],
    )
    paths = set(listing.decode(errors="surrogateescape").split("\0"))
    if "tests.bats" not in paths:
        print(
            f"{tip[:9]} is missing tests.bats. Restore it before pushing.",
            file=sys.stderr,
        )
        return False
    bats = subprocess.check_output(
        ["git", "cat-file", "blob", f"{tip}:tests.bats"],
        text=True,
    )
    _, begin, tail = bats.partition(BEGIN)
    actual, end, _ = tail.partition(END)
    fixtures = sorted(
        (match[1], match[2])
        for path in paths
        if (match := SOURCE.fullmatch(path)) is not None
    )
    blocks: list[str] = []
    refresh: list[str] = []
    for prefix, name in fixtures:
        folder = f"tests/{prefix}{name}"
        title = f"XFAIL: {name}" if prefix != "" else name
        runner = "run_xfail_test" if prefix != "" else "run_test"
        blocks.append(f'@test "{title}" {{\n    {runner} "{folder}"\n}}\n')
        missing = [
            f"{folder}/{file}"
            for file in ("main.rs", "Cargo.toml")
            if f"{folder}/{file}" not in paths
        ]
        if missing != []:
            print(f"{tip[:9]} is missing {', '.join(missing)}", file=sys.stderr)
            refresh.append(name)

    stale = begin == "" or end == "" or actual != "\n".join(blocks)
    if stale:
        print(
            f"{tip[:9]} has stale fixture registrations in tests.bats", file=sys.stderr
        )
        registered = set(actual.rstrip("\n").split("\n\n"))
        refresh.extend(
            name
            for (_, name), block in zip(fixtures, blocks, strict=True)
            if block.rstrip("\n") not in registered
        )
        if refresh == [] and fixtures != []:
            refresh.append(fixtures[0][1])
    if stale or refresh != []:
        names = shlex.join(dict.fromkeys(refresh))
        print(f"Run ./test.sh --transpile-only {names}", file=sys.stderr)
        print(
            "Commit tests.bats and the generated snapshots before pushing.",
            file=sys.stderr,
        )
        return False
    return True


def main() -> int:
    tips = dict.fromkeys(line.split()[1] for line in sys.stdin)
    result = 0
    for tip in tips:
        if tip.strip("0") != "" and not check(tip):
            result = 1
    return result


if __name__ == "__main__":
    sys.exit(main())
