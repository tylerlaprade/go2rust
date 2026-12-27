import unittest
from contextlib import redirect_stdout
from io import StringIO
from pathlib import Path
from subprocess import CompletedProcess
from tempfile import TemporaryDirectory
from unittest.mock import patch

import random_statements
import rules_lines as lines
from choices import Choices

WARNED = "   Compiling x\nwarning: x@0.1.0: this build leaves out Go lines\n"
CRASHED = f"{lines.CRASH}\n\ngo2rust: no Go lines\nmain.main()\n"


class LineTests(unittest.TestCase):
    def test_a_wrong_line_is_wrong_and_a_missing_one_unknown(self) -> None:
        go = "f0.1 12 true\nf0.2 14 true\n"
        for rust, same, unknown, wrong in [
            (go, 2, 0, 0),
            (go.replace("12 true", "0 false"), 1, 1, 0),
            (go.replace("12", "13"), 1, 0, 1),
            (go.replace("12", "0"), 1, 0, 1),
            (go.replace("f0.1", "f0.2"), 1, 0, 1),
        ]:
            with self.subTest(rust=rust):
                counts, problems = lines.compare(go, rust)
                self.assertEqual(
                    (counts["same"], counts["unknown"], counts["wrong"]),
                    (same, unknown, wrong),
                )
                self.assertEqual(len(problems), wrong)

    def test_a_nil_read_may_have_the_line_of_an_unoptimized_build(self) -> None:
        error = "nil pointer dereference"
        go, slow = f"p1.nil 5 true {error}\n", f"p1.nil 6 true {error}\n"
        for want, got, unoptimized, count in [
            (go, slow, slow, "reordered"),
            (go, slow, go, "wrong"),
            (go, slow.replace("6", "7"), slow, "wrong"),
            (go, slow.replace("nil pointer", "index"), slow, "wrong"),
            (go, go.replace("5 true", "0 false"), slow, "unknown"),
            ("p1 returned\n", slow, slow, "wrong"),
            (
                "p1.panic 5 true x\n",
                "p1.panic 6 true x\n",
                "p1.panic 6 true x\n",
                "wrong",
            ),
            ("f1.2 5 true\n", "f1.2 6 true\n", "f1.2 6 true\n", "wrong"),
        ]:
            with self.subTest(got=got, unoptimized=unoptimized):
                self.assertEqual(lines.compare(want, got, unoptimized)[0], {count: 1})

    def test_only_a_return_may_have_its_functions_closing_brace(self) -> None:
        text = """func f0(x int) int {
\tdefer mark("f0.1")
\tfunc() {
\t\tdefer mark("f0.2")
\t\tif x > 1 {
\t\t\treturn
\t\t}
\t}()
\tif x > 4 {
\t\tpanic("p")
\t}
\treturn x
}
"""
        exits = lines.returns_and_braces(text)
        self.assertEqual(exits, {"f0.1": ({"12"}, "13"), "f0.2": ({"6"}, "8")})
        for go, rust, count in [
            ("f0.1 12 true\n", "f0.1 13 true\n", "brace"),
            ("f0.2 6 true\n", "f0.2 8 true\n", "brace"),
            ("f0.1 13 true\n", "f0.1 13 true\n", "same"),
            ("f0.1 12 true\n", "f0.1 8 true\n", "wrong"),
            ("f0.2 6 true\n", "f0.2 13 true\n", "wrong"),
            ("f0.1 6 true\n", "f0.1 13 true\n", "wrong"),
            ("f0.1 10 true\n", "f0.1 13 true\n", "wrong"),
            ("f0.1 12 true\n", "f0.2 13 true\n", "wrong"),
            ("f0.1 13 true\n", "f0.1 12 true\n", "wrong"),
            ("p1 returned\n", "p1 13\n", "wrong"),
        ]:
            with self.subTest(go=go, rust=rust):
                self.assertEqual(lines.compare(go, rust, "", exits)[0], {count: 1})

    def test_a_return_out_of_a_range_over_a_function_has_the_loops_brace(self) -> None:
        text = """func f0(x int) {
\tdefer mark("f0.1")
\tfor i := range upto(2) {
\t\tfunc() {
\t\t\treturn
\t\t}()
\t}
\tfor i := range upto(2) {
\t\tif x > 1 {
\t\t\treturn
\t\t}
\t}
\tfor i := range 2 {
\t\treturn
\t}
}
"""
        exits = lines.returns_and_braces(text)
        self.assertEqual(exits, {"f0.1": ({"10", "12", "14"}, "16")})

    def test_a_deferred_call_that_panics_can_have_the_brace(self) -> None:
        for deferred, count in [
            ("defer func() {\nx = x / zero\n}()\n", "brace"),
            ("", "wrong"),
        ]:
            text = f"""func p1() int {{
defer where("p1")
{deferred}{random_statements.USE_ALL}
return g(
1)
}}
func main() {{
}}
"""
            written = text.splitlines()
            first = written.index("return g(") + 1
            go, brace = f"p1.panic {first} true zero\n", first + 2
            exits = lines.last_returns_and_braces(text)
            for line, expected in [
                (brace, count),
                (first + 1, "wrong"),
                (first, "same"),
            ]:
                with self.subTest(deferred=deferred, line=line):
                    rust = f"p1.panic {line} true zero\n"
                    found = lines.compare(go, rust, "", exits)[0]
                    self.assertEqual(found, {expected: 1})

    def test_another_panic_counts_only_in_the_same_statement(self) -> None:
        text = f"""{random_statements.PREAMBLE}
func p1() {{
defer where("p1")
x, b, m := 1, &box{{n: 1}}, map[string]int{{}}
_, _ = b, m
{{
b.next.
n = x / zero
}}
{{
nm["k"] = 1
}}
}}
func main() {{
p1()
}}
"""
        first = text.splitlines().index("b.next.") + 1
        nil = "runtime error: invalid memory address or nil pointer dereference"
        go = f"p1.panic {first + 1} true runtime error: integer divide by zero\n"
        with TemporaryDirectory() as folder:
            work = Path(folder)
            for rust, count in [
                (f"p1.nil {first} true {nil}", "other panic"),
                (f"p1.nil 0 false {nil}", "unknown"),
                (f"p1.nil {first + 1} true {nil}", "wrong"),
                (f"p1.panic {first} true boom", "wrong"),
                ("p1.panic 0 false boom", "wrong"),
                (f"p2.nil 0 false {nil}", "wrong"),
                (f"p1.panic {first + 4} true assignment to entry in nil map", "wrong"),
                ("p1.panic 0 false assignment to entry in nil map", "wrong"),
                ("p1 returned", "wrong"),
            ]:
                with self.subTest(rust=rust):
                    found = lines.panics_go_can_give(text, go, rust + "\n", work)
                    self.assertEqual(
                        found, set() if count == "wrong" else {(go.strip(), rust)}
                    )
                    self.assertEqual(
                        lines.compare(go, rust, other_panics=found)[0], {count: 1}
                    )
                    elsewhere = go.replace(str(first + 1), str(first + 4))
                    self.assertEqual(
                        lines.compare(elsewhere, rust, other_panics=found)[0],
                        {"wrong": 1},
                    )

    def test_a_missing_or_extra_line_is_wrong(self) -> None:
        go = "f0.1 12 true\n"
        for rust in ["", go + go]:
            with self.subTest(rust=rust):
                self.assertTrue(lines.compare(go, rust)[1])

    def test_a_different_output_or_status_is_a_problem(self) -> None:
        good = "main.go:12 a\nmain.go:14 b\n"
        for go, rust, status, right in [
            (good, good, 0, True),
            (good, good.replace("14", "15"), 0, False),
            (good, good + good, 0, False),
            (good, good[:-1], 0, False),
            (good, good, 2, False),
            ("", "", 0, False),
        ]:
            with self.subTest(go=go, rust=rust, status=status):
                problems = lines.output_problems(
                    CompletedProcess(["go"], 0, go, ""),
                    CompletedProcess(["rust"], status, rust, ""),
                )
                self.assertEqual(not problems, right)

    def test_an_unreliable_go_gives_way_to_the_saved_output(self) -> None:
        good, bad = "main.go:12 a\n", "main.go:13 a\n"
        unreliable = {"GO2RUST_NATIVE_GO": "unreliable"}
        for go, rust, settings, right in [
            (bad, good, unreliable, True),
            (bad, bad, unreliable, False),
            (bad, bad, {}, True),
            (bad, good, {}, False),
        ]:
            with (
                self.subTest(go=go, rust=rust, settings=settings),
                TemporaryDirectory() as folder,
                redirect_stdout(StringIO()),
            ):
                saved, answers = (
                    Path(folder, "expected_output.txt"),
                    {"go": go, "rust": rust},
                )
                saved.write_text(good, encoding="utf-8")

                def run(
                    exe: Path, answers: dict[str, str] = answers
                ) -> CompletedProcess[str]:
                    return CompletedProcess([exe], 0, answers[exe.name], "")

                with patch.object(lines, "printed", run):
                    self.assertEqual(
                        lines.same_output(
                            "x", Path("go"), Path("rust"), saved, settings
                        ),
                        right,
                    )

    def test_seed_reproduces_the_program(self) -> None:
        self.assertEqual(lines.program(5, 20), lines.program(5, 20))
        self.assertNotEqual(lines.program(5, 20), lines.program(6, 20))

    def test_seed_reproduces_the_statements(self) -> None:
        first, again, other = (
            random_statements.program(Choices(seed), 20) for seed in (5, 5, 6)
        )
        self.assertEqual(first, again)
        self.assertNotEqual(first, other)

    def test_a_build_without_flags_warns_and_prints_no_line(self) -> None:
        quiet = "  at . 0 false\n"
        self.assertEqual(lines.unflagged_problems(WARNED, quiet), [])
        for report, output in [
            ("   Compiling x\n", quiet),
            (WARNED + WARNED, quiet),
            (WARNED, "  at main.go 52 true\n"),
            (WARNED, " main.trace:9"),
            (WARNED, "\t/x/main.go:7\n"),
        ]:
            with self.subTest(report=report, output=output):
                self.assertEqual(len(lines.unflagged_problems(report, output)), 1)

    def test_windows_refuses_the_shared_c_runtime(self) -> None:
        refused = (
            "error: gort@0.1.0: Build from the generated crate directory or "
            "add -C target-feature=+crt-static to your Windows Rust flags.\n"
        )
        self.assertTrue(lines.refuses_shared_runtime(101, refused))
        self.assertFalse(lines.refuses_shared_runtime(0, refused))
        self.assertFalse(lines.refuses_shared_runtime(101, "error: linking failed\n"))

    def test_only_windows_builds_get_the_static_c_runtime(self) -> None:
        for system in ("nt", "posix"):
            for way, settings in lines.unflagged_ways(system).items():
                with self.subTest(system=system, way=way):
                    flags = settings.get("RUSTFLAGS", "").split()
                    self.assertEqual(lines.STATIC_RUNTIME in flags, system == "nt")
                    self.assertNotIn("llvm-args", " ".join(flags))

    def test_a_crash_keeps_its_message_and_says_why_lines_are_missing(self) -> None:
        self.assertEqual(lines.crash_problems(CRASHED), [])
        for bad in [
            CRASHED.replace("[5]", "[4]"),
            CRASHED.replace("go2rust: no Go lines\n", ""),
            CRASHED.replace("go2rust: no Go lines\n", "go2rust: no Go lines\n" * 2),
        ]:
            with self.subTest(bad=bad):
                self.assertEqual(len(lines.crash_problems(bad)), 1)

    def test_only_windows_may_miss_more_lines(self) -> None:
        for seed in 1, 2:
            self.assertTrue(lines.few_unknown(0.12, "posix", seed))
            self.assertFalse(lines.few_unknown(0.121, "posix", seed))
        self.assertTrue(lines.few_unknown(205 / 751, "nt", 1))
        self.assertFalse(lines.few_unknown(206 / 751, "nt", 1))

    def test_a_crash_gives_gos_lines_or_says_why_not(self) -> None:
        go = "main.at(...)\n\t/x/main.go:8\nmain.main()\n\t/x/main.go:14 +0x1c\n"
        missing = go.replace("/x/main.go:14", "?:0")
        why = "go2rust: ?:0 means the Go line is unknown.\n"
        self.assertEqual(lines.crash_line_problems(go, go), [])
        self.assertEqual(lines.crash_line_problems(go, missing + why), [])
        for bad in [go.replace(":14", ":13"), missing, missing + why * 2, go + why]:
            with self.subTest(bad=bad):
                self.assertEqual(len(lines.crash_line_problems(go, bad)), 1)


if __name__ == "__main__":
    unittest.main()
