package main

import (
	"bytes"
	"errors"
	"fmt"
	"io"
	"io/fs"
	"maps"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"runtime"
	"slices"
	"strings"
	"sync"
	"testing"

	"golang.org/x/tools/go/packages"

	"go2rust/plain"
)

func plainPrograms(t *testing.T, kind string) map[string]string {
	t.Helper()
	root := filepath.Join("testdata", "plain", kind)
	entries, err := os.ReadDir(root)
	if err != nil {
		t.Fatal(err)
	}
	programs := map[string]string{}
	for _, entry := range entries {
		dir := filepath.Join(t.TempDir(), "p_"+entry.Name())
		if err := os.CopyFS(dir, os.DirFS(filepath.Join(root, entry.Name()))); err != nil {
			t.Fatal(err)
		}
		if err := writeBelow(dir, "go.mod", []byte("module example.org/p_"+entry.Name()+"\n\ngo 1.27\n")); err != nil {
			t.Fatal(err)
		}
		programs[entry.Name()] = dir
	}
	return programs
}

func eachProgram(t *testing.T, programs map[string]string, do func(name, dir string) error) {
	t.Helper()
	var wg sync.WaitGroup
	running := make(chan struct{}, 2)
	for name, dir := range programs {
		wg.Add(1)
		go func() {
			defer wg.Done()
			running <- struct{}{}
			defer func() { <-running }()
			if err := do(name, dir); err != nil {
				t.Errorf("%s: %v", name, err)
			}
		}()
	}
	wg.Wait()
}

func ran(cmd *exec.Cmd) (string, int, error) {
	out, err := cmd.Output()
	var exit *exec.ExitError
	if errors.As(err, &exit) {
		return string(out), exit.ExitCode(), nil
	}
	return string(out), 0, err
}

var programName = regexp.MustCompile(`(?m)^name = "(.*)"$`)

func TestPlainValuePrograms(t *testing.T) {
	programs := plainPrograms(t, "values")
	var inputs []plainInput
	for _, args := range [][]string{nil, {"missing"}, {"input"}, {"empty"}, {"terminated"}, {"long"}, {"a", "b", "c", "d", "e"}} {
		inputs = append(inputs, plainInput{args: args})
	}
	comparePlain(t, programs, inputs, "dev")
}

func TestPlainProgramsDoWhatGoDoes(t *testing.T) {
	plainProgramsMatchGo(t, plainPrograms(t, "accepted"), "dev")
}

func plainProgramsMatchGo(t *testing.T, programs map[string]string, profiles ...string) {
	t.Helper()
	comparePlain(t, programs, []plainInput{{}}, profiles...)
}

type plainInput struct {
	args   []string
	stdin  string
	shared bool
	files  map[string]string
}

const workedLines = "\n  \t\n-- note\n  function go()\n\u00a0\u3000x = 1 \u2003\n\xff\n \xff \n\xff \xe2\x80\n\u2003\xa0 \x85\nend\xc2\u00a0\n\v\f\u0085\n\u200bkept\u200b\n  --\xff  "

func TestPlainFiles(t *testing.T) {
	inputs := []plainInput{{}}
	for _, path := range []string{"", ".", "missing", "input/missing", "input", "empty", "terminated", "long"} {
		inputs = append(inputs, plainInput{args: []string{path}, stdin: "   y\nrest", shared: true})
	}
	for _, data := range []string{strings.Repeat("x", 65535) + "\nend", strings.Repeat("x", 65535), strings.Repeat("x", 65536), "AλB\r\n\xffQ\x00\r", workedLines} {
		inputs = append(inputs, plainInput{args: []string{"sample"}, files: map[string]string{"sample": data}})
	}
	if runtime.GOOS != "windows" {
		inputs = append(inputs, plainInput{args: []string{"missing\xff"}})
	}
	comparePlain(t, plainPrograms(t, "files"), inputs, "dev", "release")
}

func TestPlainLog(t *testing.T) {
	inputs := []plainInput{{}}
	for _, path := range []string{"", ".", "missing", "input", "terminated", "long"} {
		inputs = append(inputs, plainInput{args: []string{path}})
	}
	inputs = append(inputs, plainInput{args: []string{"two", "files"}})
	if runtime.GOOS != "windows" {
		inputs = append(inputs, plainInput{args: []string{"missing\xff"}})
	}
	comparePlain(t, plainPrograms(t, "log"), inputs, "dev")
}

func TestPlainAnswersLeaveWhatGoLeaves(t *testing.T) {
	var numbers strings.Builder
	for n := range 6000 {
		fmt.Fprintln(&numbers, 1000+n)
	}
	var inputs []plainInput
	for _, n := range []int{1, 4094, 4095, 4096, 4097, 9000} {
		inputs = append(inputs, plainInput{stdin: strings.Repeat("a", n) + "\n" + numbers.String(), shared: true})
	}
	comparePlain(t, map[string]string{"typed_lines": plainPrograms(t, "input")["typed_lines"]}, inputs, "dev")
}

func TestPlainInput(t *testing.T) {
	var inputs []plainInput
	for _, s := range []string{
		"",
		"hello",
		"\xe2\x82",
		"\xe2a\n",
		"\xe2\x82\n1 2",
		"a\n1 2",
		"a\n0x_f 07 0B_1 0o_7 12__3 0_",
		"a b\n",
		"a\n1x2",
		"a\n1\r\n2",
		"a\n1\xe2x2",
		"a\n18446744073709551616",
		"  June\t\r\n0 12 0077 0o33 0X_FF 0b1010 \r\n",
		" café\u2003\n1_2 0_7 -1 +2 3 4\n",
		"\n18446744073709551615 18446744073709551616 0X 0B_ 1__2 3_ \n",
		"x y42 \t4x5;6x7x8 xxx",
		"\xff\xe2\x82q\n 08 09 0o7 0B10 1_4 0x_7\n",
		"今夜\n@\u2003_1 \x00x 0x__8 32 0x2a",
		" name\n0 1 2 3 4 5 tail",
		"-7 0x7f 2.5 true word\nrest",
		"9223372036854775808 1",
		"-0b11 128\n1.5e1 F x\n",
		"1 -128 0x1p-2 T",
		"3 4\n1.6 yes no\n",
	} {
		inputs = append(inputs, plainInput{stdin: s})
	}
	inputs = append(inputs, plainInput{stdin: "a\n1 2 3 4 5 6 \nremaining", shared: true})
	inputs = append(inputs, plainInput{stdin: "stop\n" + strings.Repeat("rest\n", 3000), shared: true})
	for _, n := range []int{4095, 4096, 8191, 65535, 65536} {
		inputs = append(inputs, plainInput{stdin: "a\r\n\n" + strings.Repeat("\xff", n) + "\r\nb\r"})
	}
	comparePlain(t, plainPrograms(t, "input"), inputs, "dev")
}

func TestPlainInputOpenOnlyForWriting(t *testing.T) {
	for _, tc := range []struct{ kind, name, want string }{
		{"input", "lines_until", "failed to read: read /dev/stdin: "},
		{"files", "bytes", "45 45 45 45\nnothing to read\n"},
	} {
		inGo, inRust := bothPrograms(t, tc.kind, tc.name)
		want, got := printedWithUnreadableInput(t, inGo), printedWithUnreadableInput(t, inRust)
		if got != want || !strings.Contains(want, tc.want) {
			t.Errorf("%s: printed %q, and in Go %q", tc.name, got, want)
		}
	}
}

func printedWithUnreadableInput(t *testing.T, program string) string {
	t.Helper()
	file, err := os.OpenFile(filepath.Join(t.TempDir(), "written"), os.O_WRONLY|os.O_CREATE, 0600)
	if err != nil {
		t.Fatal(err)
	}
	defer file.Close()
	cmd := exec.Command(program, "missing")
	cmd.Stdin = file
	printed, err := cmd.CombinedOutput()
	if err != nil {
		t.Fatal(err)
	}
	return string(printed)
}

func bothPrograms(t *testing.T, kind, name string) (inGo, inRust string) {
	t.Helper()
	source := plainPrograms(t, kind)[name]
	out := filepath.Join(t.TempDir(), "out")
	if printed, err := printedBy(t, func() error {
		return writeProgram(source, out, nil, []string{runtime.GOOS + "/" + runtime.GOARCH}, false)
	}); err != nil {
		t.Fatal(printed, err)
	}
	build := exec.Command("cargo", "build", "--quiet", "--jobs", "2")
	build.Dir = out
	build.Env = append(os.Environ(), "CARGO_TARGET_DIR="+filepath.Join(out, "target"))
	if printed, err := build.CombinedOutput(); err != nil {
		t.Fatalf("%v\n%s", err, printed)
	}
	inGo = filepath.Join(source, "in-go.exe")
	build = exec.Command("go", "build", "-o", inGo, ".")
	build.Dir = source
	if printed, err := build.CombinedOutput(); err != nil {
		t.Fatalf("%v\n%s", err, printed)
	}
	inRust = filepath.Join(out, "target", "debug", "p_"+name)
	if runtime.GOOS == "windows" {
		inRust += ".exe"
	}
	return inGo, inRust
}

func comparePlain(t *testing.T, programs map[string]string, inputs []plainInput, profiles ...string) {
	t.Helper()
	workspace := t.TempDir()

	host := []string{runtime.GOOS + "/" + runtime.GOARCH}
	printed, err := printedBy(t, func() error {
		eachProgram(t, programs, func(name, dir string) error {
			return writeProgram(dir, filepath.Join(workspace, name), nil, host, false)
		})
		return nil
	})
	if err != nil {
		t.Fatal(printed, err)
	}
	reader, err := filepath.Abs(filepath.Join("..", "..", "go_input"))
	if err != nil {
		t.Fatal(err)
	}
	needsReader := false
	settings := "[workspace]\nresolver = \"3\"\nmembers = [\"*\"]\nexclude = [\"target\"]\n"
	binaries := map[string]string{}
	for name := range programs {
		written := readTree(t, filepath.Join(workspace, name))
		for file := range written {
			if strings.HasPrefix(file, "vendor/") {
				t.Fatalf("%s isn't written as a plain program", name)
			}
		}
		binaries[name] = programName.FindStringSubmatch(written["Cargo.toml"])[1]
		needsReader = needsReader || strings.Contains(written["Cargo.toml"], "\ngo_input = ")
		if strings.HasSuffix(written["Cargo.toml"], overflowsAsGoDoes) {
			settings += "\n[profile.dev.package." + binaries[name] + "]\noverflow-checks = false\n"
		}
	}
	if needsReader {
		if _, err := os.Stat(filepath.Join(reader, "Cargo.toml")); err != nil {
			t.Fatalf("these programs read input through go_input, which has to be at %s until it's published: %v", reader, err)
		}
		settings += fmt.Sprintf("\n[patch.crates-io]\ngo_input = { path = %q }\n", reader)
	}
	if err := writeBelow(workspace, "Cargo.toml", []byte(settings)); err != nil {
		t.Fatal(err)
	}
	cargo := func(args ...string) *exec.Cmd {
		command := exec.Command("cargo", args...)
		command.Dir = workspace
		command.Env = append(os.Environ(), "RUSTFLAGS=", "CARGO_TARGET_DIR="+filepath.Join(workspace, "target"), "CARGO_BUILD_JOBS=2")
		return command
	}
	for _, profile := range profiles {
		build := cargo("build", "--quiet", "--keep-going", "--profile", profile)
		if out, err := build.CombinedOutput(); err != nil {
			t.Fatalf("%v\n%s", err, out)
		}
	}
	eachProgram(t, programs, func(name, dir string) error {
		binary := filepath.Join(dir, "in-go.exe")
		build := exec.Command("go", "build", "-o", binary, ".")
		build.Dir = dir
		if out, err := build.CombinedOutput(); err != nil {
			return fmt.Errorf("%w\n%s", err, out)
		}
		for _, input := range inputs {
			args := input.args
			run := func(path string) (string, string, int, map[string]string, error) {
				cwd := t.TempDir()
				fixtures := map[string]string{"input": "one\n\n\xff\ntwo", "empty": "", "terminated": "\r\nλ\n\n", "long": strings.Repeat("x", 65537) + "\x00\xe2\x82"}
				maps.Copy(fixtures, input.files)
				for file, data := range fixtures {
					if err := os.WriteFile(filepath.Join(cwd, file), []byte(data), 0600); err != nil {
						return "", "", 0, nil, err
					}
				}
				cmd := exec.Command(path, args...)
				cmd.Dir = cwd
				var stdin *os.File
				if input.shared {
					var fileErr error
					stdin, fileErr = os.CreateTemp(t.TempDir(), "stdin")
					if fileErr != nil {
						return "", "", 0, nil, fileErr
					}
					defer stdin.Close()
					if _, err := stdin.WriteString(input.stdin); err != nil {
						return "", "", 0, nil, err
					}
					if _, err := stdin.Seek(0, io.SeekStart); err != nil {
						return "", "", 0, nil, err
					}
					cmd.Stdin = stdin
				} else {
					cmd.Stdin = strings.NewReader(input.stdin)
				}
				var stderr bytes.Buffer
				cmd.Stderr = &stderr
				out, exit, err := ran(cmd)
				files := readTree(t, cwd)
				if stdin != nil {
					rest, readErr := io.ReadAll(stdin)
					if readErr != nil {
						return "", "", 0, nil, readErr
					}
					files["/unread stdin"] = string(rest)
				}
				return out, stderr.String(), exit, files, err
			}
			want, goErr, wantExit, goFiles, err := run(binary)
			if err != nil {
				return err
			}
			printed, _, panicExit := strings.Cut("\n"+goErr, "\npanic: ")
			panicExit = panicExit && wantExit == 2
			if panicExit {
				wantExit = 101
			}
			for _, profile := range profiles {
				folder := profile
				if folder == "dev" {
					folder = "debug"
				}
				got, rustErr, exit, rustFiles, err := run(filepath.Join(workspace, "target", folder, binaries[name]))
				if err != nil {
					return err
				}
				if !maps.Equal(rustFiles, goFiles) {
					return fmt.Errorf("built for %s with input %+v, files differ: %v (Go %v)", profile, input, slices.Sorted(maps.Keys(rustFiles)), slices.Sorted(maps.Keys(goFiles)))
				}
				if got != want || exit != wantExit || !panicExit && rustErr != goErr || panicExit && !panicsAfter("\n"+rustErr, printed+"\n") {
					return fmt.Errorf("built for %s with input %+v, exit %d (Go %d), stderr %q (Go %q), %s", profile, input, exit, wantExit, rustErr, goErr, firstDifference(got, want))
				}
			}
		}

		return nil
	})
}

func panicsAfter(stderr, printed string) bool {
	rest, ok := strings.CutPrefix(stderr, printed)
	return ok && strings.HasPrefix(strings.TrimPrefix(rest, "\n"), "thread '")
}

var (
	hidesAWarning = regexp.MustCompile(`(?m)#!?\[[^\]]*\b(?:allow|expect)\s*\(`)
	quietFlag     = regexp.MustCompile(`(?:-A|--allow|--cap-lints).*`)
	lintTable     = regexp.MustCompile(`(?m)^\s*\[(?:workspace\.)?lints\b.*\n(?:[^\[\n].*\n|\n)*|^\s*(?:workspace\.)?lints\b.*`)
	loweredLint   = regexp.MustCompile(`(?m)^(?:\[lints\.rust\]|(?:arithmetic_overflow|unconditional_panic) = "warn")?\n`)
)

func hiddenWarning(file, text string) string {
	if strings.HasSuffix(file, ".toml") {
		for _, table := range lintTable.FindAllString(text, -1) {
			if other := loweredLint.ReplaceAllString(table, ""); other != "" {
				return other
			}
		}
		return quietFlag.FindString(text)
	}
	return hidesAWarning.FindString(text)
}

func TestOnlyALoweredLintIsLetThrough(t *testing.T) {
	const lowered = "[package]\nname = \"p\"\n\n[lints.rust]\narithmetic_overflow = \"warn\"\nunconditional_panic = \"warn\"\n\n[profile.dev]\noverflow-checks = false\n"
	if found := hiddenWarning("Cargo.toml", lowered); found != "" {
		t.Errorf("a lowered lint is refused: %q", found)
	}
	for _, manifest := range []string{
		strings.Replace(lowered, `overflow = "warn"`, `overflow = "allow"`, 1),
		strings.Replace(lowered, `panic = "warn"`, `panic = { level = "allow", priority = 1 }`, 1),
		strings.Replace(lowered, "unconditional_panic", "dead_code", 1),
		strings.Replace(lowered, "[lints.rust]", "[lints.clippy]", 1),
		strings.Replace(lowered, "[lints.rust]", "[workspace.lints.rust]", 1),
		lowered + "\n[lints.clippy]\nall = \"allow\"\n",
		"[lints]\nworkspace = true\n",
		"lints.rust.dead_code = \"allow\"\n",
	} {
		if hiddenWarning("Cargo.toml", manifest) == "" {
			t.Errorf("nothing is found in\n%s", manifest)
		}
	}
	for _, flags := range []string{`rustflags = ["-Awarnings"]`, `rustflags = ["-A", "dead_code"]`, `rustflags = "--cap-lints allow"`} {
		if hiddenWarning(".cargo/config.toml", flags+"\n") == "" {
			t.Errorf("nothing is found in %s", flags)
		}
	}
	for _, rust := range []string{"#![allow(dead_code)]", "#[expect(unused)]", "#[cfg_attr(all(), allow(dead_code))]"} {
		if hiddenWarning("src/main.rs", rust+"\n") == "" {
			t.Errorf("nothing is found in %s", rust)
		}
	}
}

func TestNoSmallProgramHidesAWarning(t *testing.T) {
	host := []string{runtime.GOOS + "/" + runtime.GOARCH}
	for _, kind := range []string{"accepted", "values", "files", "input", "log"} {
		eachProgram(t, plainPrograms(t, kind), func(name, dir string) error {
			out := filepath.Join(dir, "in-rust")
			if err := writeProgram(dir, out, nil, host, false); err != nil {
				return err
			}
			for file, text := range readTree(t, out) {
				if found := hiddenWarning(file, text); found != "" {
					return fmt.Errorf("%s has %s", file, found)
				}
			}
			return nil
		})
	}
}

func TestHelloWorldIsFiveLines(t *testing.T) {
	out := filepath.Join(t.TempDir(), "out")
	if printed, err := printedBy(t, func() error {
		return runWhole(plainPrograms(t, "accepted")["1hello"], out, t.TempDir(), []string{runtime.GOOS + "/" + runtime.GOARCH}, false)
	}); err != nil {
		t.Fatal(printed, err)
	}
	written := readTree(t, out)
	if want := "// Translated from Go by go2rust.\n\nfn main() {\n    println!(\"Hello, World!\");\n}\n"; written["src/main.rs"] != want {
		t.Errorf("main.rs is\n%s\nand should be\n%s", written["src/main.rs"], want)
	}
	if want := "[package]\nname = \"p_1hello\"\nversion = \"0.1.0\"\nedition = \"2024\"\n"; written["Cargo.toml"] != want {
		t.Errorf("Cargo.toml is\n%s\nand should be\n%s", written["Cargo.toml"], want)
	}
}

func firstDifference(got, want string) string {
	gotLines, wantLines := strings.Split(got, "\n"), strings.Split(want, "\n")
	for i := range min(len(gotLines), len(wantLines)) {
		if gotLines[i] != wantLines[i] {
			return fmt.Sprintf("line %d is\n%s\nand in Go\n%s", i+1, gotLines[i], wantLines[i])
		}
	}
	return fmt.Sprintf("it printed %d lines and Go %d", len(gotLines), len(wantLines))
}

func TestProgramsThatNeedTheLibraryKeepIt(t *testing.T) {
	eachProgram(t, plainPrograms(t, "refused"), func(name, dir string) error {
		why, err := os.ReadFile(filepath.Join(dir, "why.txt"))
		if err != nil {
			return err
		}
		loaded, err := packages.Load(loadConfig(packages.LoadAllSyntax|packages.NeedEmbedFiles, dir, runtime.GOOS+"/"+runtime.GOARCH, buildFlags{}), ".")
		if err != nil {
			return err
		}
		if whys := strings.Join(plain.Check(loaded[0]), "\n"); !strings.Contains(whys, strings.TrimSpace(string(why))) {
			return fmt.Errorf("it is refused for\n%s\nand not for\n%s", whys, why)
		}
		return nil
	})
}

func TestAProgramIsPlainOnEverySystemOrNone(t *testing.T) {
	for name, dir := range plainPrograms(t, "one_system") {
		out := filepath.Join(t.TempDir(), "out")
		if printed, err := printedBy(t, func() error { return runWhole(dir, out, savedForTests, oneOfEach, false) }); err != nil {
			t.Fatal(printed, err)
		}
		if _, err := os.Stat(filepath.Join(out, "vendor")); err != nil {
			t.Errorf("%s: %v", name, err)
		}
	}
}

func TestPlainProgramKeepsGoSettings(t *testing.T) {
	t.Setenv("GOWORK", "")
	const older = "no rule covers a program whose settings are those of Go 1.21 when its module is for Go 1.24"
	module := func(lines string) string { return "module example.org/settings\n\n" + lines + "\n" }
	directive := func(setting string) string { return "//go:debug " + setting + "\n" + emptyProgram }
	for _, test := range []struct {
		name, mod, program, work, why string
	}{
		{name: "nothing set", mod: "go 1.24", program: emptyProgram},
		{name: "no go line", program: emptyProgram},
		{name: "the value it has anyway", mod: "go 1.24\n\ngodebug randseednop=1", program: emptyProgram, why: "sets Go's own settings: randseednop=1"},
		{name: "a directive", mod: "go 1.24", program: directive("randseednop=0"), why: "main.go:1: it tells Go's compiler something: //go:debug randseednop=0"},
		{name: "a line in go.mod", mod: "go 1.24\n\ngodebug randautoseed=0", program: emptyProgram, why: "sets Go's own settings: randautoseed=0"},
		{name: "a block in go.mod", mod: "go 1.23\n\ngodebug (\n\tpanicnil=1\n\trandseednop=1\n)", program: emptyProgram, why: "sets Go's own settings: panicnil=1, randseednop=1"},
		{name: "an older default in go.mod", mod: "go 1.24\n\ngodebug default=go1.21", program: emptyProgram, why: older},
		{name: "an older default in a directive", mod: "go 1.24", program: directive("default=go1.21"), why: "//go:debug default=go1.21"},
		{name: "a workspace of another version", mod: "go 1.21", program: emptyProgram, work: "go 1.24\n\nuse ./program\n", why: "settings are those of Go 1.24 when its module is for Go 1.21"},
	} {
		t.Run(test.name, func(t *testing.T) {
			files := map[string]string{"program/go.mod": module(test.mod), "program/main.go": test.program}
			if test.work != "" {
				files["go.work"] = test.work
			}
			dir := filesIn(t, files)
			_, err := printedBy(t, func() error {
				return writeProgram(filepath.Join(dir, "program"), filepath.Join(t.TempDir(), "out"), nil, oneOfEach[:1], false)
			})
			if test.why == "" && err != nil || test.why != "" && (err == nil || !strings.Contains(err.Error(), test.why)) {
				t.Errorf("it says %v, not %q", err, test.why)
			}
		})
	}
}

func TestAProgramWithItsOwnSettingsKeepsTheLibrary(t *testing.T) {
	src := writeModule(t, map[string]string{
		"go.mod":  "module example.org/settings\n\ngo 1.27\n\ngodebug panicnil=1\n",
		"main.go": "package main\n\nimport \"fmt\"\n\nfunc half(n int) int { return n / 2 }\n\nfunc main() { fmt.Println(half(6)) }\n",
	})
	out := filepath.Join(t.TempDir(), "out")
	if printed, err := printedBy(t, func() error { return runWhole(src, out, savedForTests, oneOfEach[:1], false) }); err != nil {
		t.Fatal(printed, err)
	}
	if _, err := os.Stat(filepath.Join(out, "vendor")); err != nil {
		t.Error(err)
	}
}

func TestPlainNumbersSeededFromTheClock(t *testing.T) {
	programs := map[string]string{}
	for name, version := range map[string]string{"old": "1.21", "new": "1.24"} {
		programs[name] = writeModule(t, map[string]string{
			"go.mod": "module example.org/" + name + "\n\ngo " + version + "\n",
			"main.go": `package main

import (
	"fmt"
	"math/rand"
	"time"
)

func roll() int {
	rand.Seed(time.Now().Unix())
	return rand.Intn(1000000000)
}

func main() {
	rolls := map[int]bool{}
	for i := 0; i < 1000; i++ {
		rolls[roll()] = true
	}
	fmt.Println(len(rolls) < 10, len(rolls) > 900)
	r := rand.New(rand.NewSource(time.Now().UnixNano()))
	seen := map[int]bool{}
	inside := 0
	for i := 0; i < 1000; i++ {
		n := r.Intn(6)
		seen[n] = true
		if n >= 0 && n < 6 {
			inside++
		}
	}
	fmt.Println(len(seen), inside)
}
`,
		})
	}
	comparePlain(t, programs, []plainInput{{}}, "dev")
}

func TestAProgramWithGoTestsKeepsTheLibraryAndTheTests(t *testing.T) {
	src := writeModule(t, map[string]string{
		"go.mod":       "module example.org/tested\n\ngo 1.27\n",
		"main.go":      "package main\n\nimport \"fmt\"\n\nfunc double(n int) int { return n * 2 }\n\nfunc main() { fmt.Println(double(2)) }\n",
		"main_test.go": "package main\n\nimport \"testing\"\n\nfunc TestDouble(t *testing.T) {\n\tif double(2) != 4 {\n\t\tt.Fail()\n\t}\n}\n",
	})
	out := filepath.Join(t.TempDir(), "out")
	if printed, err := printedBy(t, func() error { return runWhole(src, out, savedForTests, nil, false) }); err != nil {
		t.Fatal(printed, err)
	}
	tests := 0
	for file, text := range readTree(t, out) {
		if !strings.HasPrefix(file, "vendor/") && strings.Contains(text, "fn TestDouble(") {
			tests++
		}
	}
	if tests != 1 {
		t.Errorf("the Go test is in %d files", tests)
	}
}

func TestAPlainOutputKeepsWhatSomeoneChanged(t *testing.T) {
	src := writeModule(t, map[string]string{
		"go.mod":  "module example.org/hello\n\ngo 1.27\n",
		"main.go": "package main\n\nimport \"fmt\"\n\n// Says hello.\nfunc main() { fmt.Println(\"hello\") }\n",
	})
	out := filepath.Join(t.TempDir(), "out")
	translate := func() error {
		_, err := printedBy(t, func() error { return runWhole(src, out, savedForTests, nil, false) })
		return err
	}
	if err := translate(); err != nil {
		t.Fatal(err)
	}
	files := readTree(t, out)
	if _, err := os.Stat(filepath.Join(out, "vendor")); !errors.Is(err, fs.ErrNotExist) {
		t.Error("the runtime is still there")
	}
	if want := "[package]\nname = \"hello\"\nversion = \"0.1.0\"\nedition = \"2024\"\n"; files["Cargo.toml"] != want {
		t.Errorf("Cargo.toml is\n%s", files["Cargo.toml"])
	}
	if !strings.HasSuffix(files["src/main.rs"], "// Says hello.\nfn main() {\n    println!(\"hello\");\n}\n") {
		t.Errorf("main.rs is\n%s", files["src/main.rs"])
	}
	if err := translate(); err != nil {
		t.Fatalf("an untouched output is refused: %v", err)
	}
	if err := writeBelow(out, "src/main.rs", []byte("mine")); err != nil {
		t.Fatal(err)
	}
	if err := translate(); err == nil || !strings.Contains(err.Error(), "changes made since") {
		t.Errorf("the error is %v", err)
	}
}

func TestAPlainOutputKeepsCommentsWhereTheyWere(t *testing.T) {
	src := writeModule(t, map[string]string{
		"go.mod": "module example.org/comments\n\ngo 1.27\n",
		"main.go": `// The file starts with a comment
// of two lines.

package main

import "fmt"

// limit has a comment.
const limit = 3 // and one beside it

// double has a comment
// of two lines.
func double(n int) int {
	// Above a return.
	return n * 2 // beside a return
}

func main() {
	// Above a loop.
	for i := 0; i < limit; i++ {
		// First in a loop.
		fmt.Println(double(i)) // beside a print
		// Last in a loop.
	}

	list := [3]int{
		// Above an element.
		1,
		2, // beside an element
		// Above the last element.
		3,
	}
	if list[0] == 1 {
		// Alone in a branch.
	} else {
		fmt.Println("// not a comment")
	}
	fmt.Println(list[1])
	// Last in main.
}
`,
	})
	out := filepath.Join(t.TempDir(), "out")
	if _, err := printedBy(t, func() error { return runWhole(src, out, savedForTests, nil, false) }); err != nil {
		t.Fatal(err)
	}
	want := `// The file starts with a comment
// of two lines.

/// limit has a comment.
const LIMIT: isize = 3; // and one beside it

/// double has a comment
/// of two lines.
fn double(n: isize) -> isize {
    // Above a return.
    n * 2 // beside a return
}

fn main() {
    // Above a loop.
    for i in 0isize..LIMIT {
        // First in a loop.
        println!("{}", double(i)); // beside a print
        // Last in a loop.
    }
    let list: [isize; 3] = [
        // Above an element.
        1, 2, // beside an element
        // Above the last element.
        3,
    ];
    if list[0] == 1 {
        // Alone in a branch.
    } else {
        println!("// not a comment");
    }
    println!("{}", list[1]);
    // Last in main.
}
`
	if got := readTree(t, out)["src/main.rs"]; !strings.HasSuffix(got, "\n"+want) {
		t.Errorf("main.rs is\n%q", got)
	}
}

func TestNeighboringMethodsShareAnImplBlock(t *testing.T) {
	src := writeModule(t, map[string]string{
		"go.mod": "module example.org/methods\n\ngo 1.27\n",
		"main.go": `package main

import "fmt"

type point struct{ x, y int }

// sum adds both parts.
func (p point) sum() int {
	return p.x + p.y
} // beside sum

// Between two methods.

// double doubles the sum.
func (p point) double() int { return p.sum() * 2 }

type size struct{ n int }

func (s size) half() int { return s.n / 2 }

func (p point) first() int { return p.x }

// Between two types' methods.

func (s size) twice() int { return s.n * 2 }

func main() {
	p, s := point{1, 2}, size{4}
	fmt.Println(p.sum(), p.double(), p.first(), s.half(), s.twice())
}
`,
	})
	out := filepath.Join(t.TempDir(), "out")
	if _, err := printedBy(t, func() error { return runWhole(src, out, savedForTests, nil, false) }); err != nil {
		t.Fatal(err)
	}
	want := `
impl Point {
    /// sum adds both parts.
    fn sum(self) -> isize {
        self.x + self.y
    } // beside sum

    // Between two methods.

    /// double doubles the sum.
    fn double(self) -> isize {
        self.sum() * 2
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
struct Size {
    n: isize,
}

impl Size {
    fn half(self) -> isize {
        self.n / 2
    }
}

impl Point {
    fn first(self) -> isize {
        self.x
    }
}

// Between two types' methods.

impl Size {
    fn twice(self) -> isize {
        self.n * 2
    }
}

fn main() {
`
	if got := readTree(t, out)["src/main.rs"]; !strings.Contains(got, want) {
		t.Errorf("main.rs is\n%s", got)
	}
}

func TestAPlainOutputKeepsTheCommentsOfAScannersError(t *testing.T) {
	src := writeModule(t, map[string]string{
		"go.mod": "module example.org/comments\n\ngo 1.27\n",
		"main.go": `package main

import (
	"bufio"
	"fmt"
	"os"
)

func main() {
	file, err := os.Open(".")
	if err != nil {
		return
	}
	defer file.Close()
	lines := bufio.NewScanner(file)
	n := 0
	for lines.Scan() {
		n++
	}
	// Reading a folder fails.
	if lines.Err() != nil {
		// Alone in a branch.
		fmt.Println("no lines")
	}
	fmt.Println(n)
}
`,
	})
	out := filepath.Join(t.TempDir(), "out")
	if _, err := printedBy(t, func() error { return runWhole(src, out, savedForTests, nil, false) }); err != nil {
		t.Fatal(err)
	}
	want := `
    // Reading a folder fails.
    if lines.error.is_some() {
        // Alone in a branch.
        println!("no lines");
`
	if got := readTree(t, out)["src/main.rs"]; !strings.Contains(got, want) {
		t.Errorf("main.rs is\n%s", got)
	}
}

func TestPlainRefusalLeavesNoOutput(t *testing.T) {
	src := writeModule(t, map[string]string{"go.mod": "module example.org/unsupported\n\ngo 1.27\n", "main.go": "package main\nimport \"net\"\nfunc main(){\n net.ParseIP(\"\")\n net.ParseIP(\"bad\")\n}\n"})
	out := filepath.Join(t.TempDir(), "out")
	err := writeProgram(src, out, nil, []string{"linux/amd64"}, false)
	if err == nil || !strings.Contains(err.Error(), "main.go:4: it uses net.ParseIP") || !strings.Contains(err.Error(), "main.go:5: it uses net.ParseIP") {
		t.Fatalf("want both calls in %v", err)
	}
	if _, err := os.Stat(out); !errors.Is(err, fs.ErrNotExist) {
		t.Fatalf("unexpected output: %v", err)
	}
}

func TestPlainLocalPackages(t *testing.T) {
	src := writeModule(t, map[string]string{
		"go.mod": "module example.org/example\n\ngo 1.27\n",
		"main.go": `package main
import("fmt"; calc "example.org/example/mathpart")
func main(){fmt.Println(calc.Double(2),calc.Point{X:3}.X)}
`,
		"mathpart/public.go": `package mathpart
type Point struct{X int}
func Double(x int)int{return plus(x,x)}
`,
		"mathpart/private.go": `package mathpart
func plus(x,y int)int{return x+y}
`,
		"mathpart/public_test.go": `package mathpart_test
import "testing"
func TestValue(t *testing.T){}
`,
	})
	out := filepath.Join(t.TempDir(), "out")
	printed, err := printedBy(t, func() error { return writeProgram(src, out, nil, oneOfEach[:1], false) })
	if err != nil {
		t.Fatal(err)
	}
	files := readTree(t, out)
	module := files["src/mathpart.rs"]
	if !strings.Contains(printed, "mathpart/public_test.go") || !strings.Contains(printed, "left out") || !strings.Contains(module, "pub fn double") || !strings.Contains(module, "fn plus") || strings.Contains(module, "pub fn plus") || !strings.Contains(files["src/main.rs"], "mod mathpart;") {
		t.Fatalf("%s\n%v", printed, files)
	}
}

func TestPlainLocalRefusals(t *testing.T) {
	src := writeModule(t, map[string]string{
		"go.mod": "module example.org/example\n\ngo 1.27\n",
		"main.go": `package main
import ("net";"example.org/example/helper")
func main(){net.ParseIP(""); helper.Run()}
`,
		"helper/command.go": `package helper
import "net/url"
var Count int
func init(){Count++}
func Run(){url.Parse("")}
`})
	err := writeProgram(src, filepath.Join(t.TempDir(), "out"), nil, oneOfEach[:1], false)
	if err == nil {
		t.Fatal("unsupported packages were written")
	}
	for _, want := range []string{"main.go:3: it uses net.ParseIP", "helper/command.go:5: it uses net/url.Parse", "a package variable", "or is init"} {
		if !strings.Contains(err.Error(), want) {
			t.Errorf("missing %q in %v", want, err)
		}
	}
}

func TestTextFromAnotherPackageIsNotTakenForASCII(t *testing.T) {
	src := writeModule(t, map[string]string{
		"go.mod":         "module example.org/example\n\ngo 1.27\n",
		"main.go":        "package main\n\nimport \"example.org/example/voice\"\n\nfunc main() {\n\tvoice.Shout(\"\u00e9\")\n\tvoice.Greet()\n}\n",
		"voice/voice.go": "package voice\n\nimport (\n\t\"fmt\"\n\t\"strings\"\n)\n\nfunc Shout(s string) { fmt.Println(strings.ToUpper(s)) }\n\nfunc Greet() { Shout(\"hello\") }\n",
	})
	err := writeProgram(src, filepath.Join(t.TempDir(), "out"), nil, oneOfEach[:1], false)
	if want := "voice/voice.go:8: strings.ToUpper can receive text outside ASCII"; err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("missing %q in %v", want, err)
	}
}

func TestPackagesThatStartInAnUnknownOrderAreRefused(t *testing.T) {
	started := "import \"fmt\"\nfunc say(s string)string{fmt.Println(s);return s}\nvar Name = say(\"a\")\n"
	src := writeModule(t, map[string]string{
		"go.mod": "module example.org/example\n\ngo 1.27\n",
		"main.go": `package main
import ("fmt";"example.org/example/one";"example.org/example/two")
func main(){fmt.Println(one.Name,two.Name)}
`,
		"one/one.go": "package one\n" + started,
		"two/two.go": "package two\n" + started,
	})
	err := writeProgram(src, filepath.Join(t.TempDir(), "out"), nil, oneOfEach[:1], false)
	if want := "two/two.go:4: two packages that don't import each other start variables before main"; err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("want %q, got %v", want, err)
	}
}

func TestPlainFoldedFormat(t *testing.T) {
	src := writeModule(t, map[string]string{
		"go.mod":     "module example.org/format\n\ngo 1.27\n",
		"print.go":   "package main\nimport \"fmt\"\nfunc main(){fmt.Println(1);fmt.Printf(format, 8)}\n",
		"pattern.go": "package main\n// Display width.\nconst format = \"%03d\\n\"\n",
	})
	out := filepath.Join(t.TempDir(), "out")
	if _, err := printedBy(t, func() error { return writeProgram(src, out, nil, []string{runtime.GOOS + "/" + runtime.GOARCH}, false) }); err != nil {
		t.Fatal(err)
	}
	got := readTree(t, out)["src/main.rs"]
	if strings.Contains(got, "const format") || strings.Contains(got, "dead_code") || strings.Count(got, "Display width.") != 1 || !strings.Contains(got, "Display width.\n    println!") {
		t.Fatal(got)
	}
}

func TestPlainClosedPipe(t *testing.T) {
	for _, raw := range []bool{false, true} {
		t.Run(fmt.Sprintf("raw=%t", raw), func(t *testing.T) { checkClosedPipe(t, raw) })
	}
}

func checkClosedPipe(t *testing.T, raw bool) {
	body := `import ("fmt";"os")
func main(){fmt.Print("bounded");os.Exit(37)}
`
	if raw {
		body = `import ("fmt";"os";"strings")
func main(){for _,line:=range strings.SplitAfter("bounded","/"){fmt.Print(line)};os.Exit(37)}
`
	}
	src := writeModule(t, map[string]string{
		"go.mod":  "module example.org/pipe\n\ngo 1.27\n",
		"main.go": "package main\n" + body,
	})
	dir := t.TempDir()
	out := filepath.Join(dir, "out")
	if _, err := printedBy(t, func() error { return writeProgram(src, out, nil, []string{runtime.GOOS + "/" + runtime.GOARCH}, false) }); err != nil {
		t.Fatal(err)
	}
	goBin, rustBin := filepath.Join(dir, "go.exe"), filepath.Join(dir, "rust.exe")
	for _, cmd := range []*exec.Cmd{exec.Command("go", "build", "-o", goBin, filepath.Join(src, "main.go")), exec.Command("rustc", "--edition=2024", "-o", rustBin, filepath.Join(out, "src", "main.rs"))} {
		if log, err := cmd.CombinedOutput(); err != nil {
			t.Fatalf("%v\n%s", err, log)
		}
	}
	for _, bin := range []string{goBin, rustBin} {
		reader, writer, err := os.Pipe()
		if err != nil {
			t.Fatal(err)
		}
		reader.Close()
		cmd := exec.Command(bin)
		cmd.Stdout = writer
		var stderr bytes.Buffer
		cmd.Stderr = &stderr
		err = cmd.Run()
		writer.Close()
		want := -1
		if bin == rustBin {
			want = 101
		} else if runtime.GOOS == "windows" {
			want = 37
		}
		if err == nil || cmd.ProcessState == nil || cmd.ProcessState.ExitCode() != want || (want != 101 && stderr.Len() != 0) || (want == 101 && !strings.Contains(stderr.String(), "panicked")) {
			t.Errorf("%s: %v %s, want %d", bin, err, stderr.String(), want)
		}
	}
}

func TestAFieldNamedAsItsValueIsWrittenOnce(t *testing.T) {
	dir := writeModule(t, map[string]string{
		"go.mod": "module example.org/point\n\ngo 1.27\n",
		"main.go": `package main

import "fmt"

type point struct{ x, y int }

func at(x, z int) point { return point{x: x, y: z} }

func main() { fmt.Println(at(1, 2).x + at(3, 4).y) }
`,
	})
	out := filepath.Join(t.TempDir(), "out")
	if err := writeProgram(dir, out, nil, []string{runtime.GOOS + "/" + runtime.GOARCH}, false); err != nil {
		t.Fatal(err)
	}
	if rust := readTree(t, out)["src/main.rs"]; !strings.Contains(rust, "Point { x, y: z }") {
		t.Error(rust)
	}
}

func TestPlainPromptIsFlushed(t *testing.T) {
	src := plainPrograms(t, "compile_only")["text_held_back"]
	out := filepath.Join(t.TempDir(), "out")
	if _, err := printedBy(t, func() error { return writeProgram(src, out, nil, []string{runtime.GOOS + "/" + runtime.GOARCH}, false) }); err != nil {
		t.Fatal(err)
	}
	got := readTree(t, out)["src/main.rs"]
	if !strings.Contains(got, `print!("working... ")`) || !strings.Contains(got, "stdout().flush()") {
		t.Fatal(got)
	}
}

func TestPlainInputIsReadByItsPackage(t *testing.T) {
	src := plainPrograms(t, "input")["questions"]
	out := filepath.Join(t.TempDir(), "out")
	if _, err := printedBy(t, func() error { return writeProgram(src, out, nil, []string{runtime.GOOS + "/" + runtime.GOARCH}, false) }); err != nil {
		t.Fatal(err)
	}
	files := readTree(t, out)
	if len(files) != 4 || !strings.HasSuffix(files["Cargo.toml"], "\n[dependencies]\ngo_input = \"0.1.0\"\n") || !strings.Contains(files["src/main.rs"], "io::stdout()") {
		t.Errorf("unexpected files %v with %s", slices.Sorted(maps.Keys(files)), files["Cargo.toml"])
	}
}

func TestPlainInputReadTwoWaysByTwoPackages(t *testing.T) {
	scan := "package main\nimport(\"fmt\";\"example.org/example/ask\")\nfunc main(){var n int;fmt.Scan(&n);fmt.Println(n,ask.Agrees())}\n"
	line := "package ask\nimport(\"bufio\";\"os\")\nfunc Agrees()bool{r:=bufio.NewReader(os.Stdin);s,_:=r.ReadString('\\n');return s==\"y\"}\n"
	swapped := strings.NewReplacer("package main", "package ask", "func main()", "func Count()", `;"example.org/example/ask"`, "", ",ask.Agrees()", "").Replace(scan)
	reader := "package main\nimport(\"bufio\";\"fmt\";\"os\";\"example.org/example/ask\")\nfunc main(){ask.Count();r:=bufio.NewReader(os.Stdin);s,_:=r.ReadString('\\n');fmt.Println(s==\"y\")}\n"
	for _, files := range [][2]string{{scan, line}, {reader, swapped}} {
		src := writeModule(t, map[string]string{"go.mod": "module example.org/example\n\ngo 1.27\n", "main.go": files[0], "ask/ask.go": files[1]})
		err := writeProgram(src, filepath.Join(t.TempDir(), "out"), nil, oneOfEach[:1], false)
		if err == nil || !strings.Contains(err.Error(), "both a reader and fmt.Scan") {
			t.Errorf("%v for\n%s\n%s", err, files[0], files[1])
		}
	}
}

const apart = `package main

import (
	"bufio"
	"fmt"
	"os"

	"example.org/apart/words"
)

const (
	first  = "<"
	second = ">" // the end
)

type pair struct{ a, b int }

func main() {
	file, err := os.Open(os.Args[1])
	if err != nil {
		fmt.Println(err)
		return
	}
	defer file.Close()
	m := map[string]int{"a": words.One()}
	p := pair{1, m["a"]}
	s := bufio.NewScanner(file)
	for s.Scan() {
		fmt.Println(first+s.Text()+second, p.a, p.b)
	}
}
`

func TestPlainItemsStandApart(t *testing.T) {
	src := writeModule(t, map[string]string{
		"go.mod":       "module example.org/apart\n\ngo 1.27\n",
		"main.go":      apart,
		"words/one.go": "package words\n\nfunc One() int { return 1 }\n",
	})
	out := filepath.Join(t.TempDir(), "out")
	if printed, err := printedBy(t, func() error {
		return writeProgram(src, out, nil, []string{runtime.GOOS + "/" + runtime.GOARCH}, false)
	}); err != nil {
		t.Fatal(printed, err)
	}
	got := readTree(t, out)["src/main.rs"]
	for _, want := range []string{
		"\n\nmod helpers;\nmod words;\n\nuse helpers::{open_file, scan_lines, write_bytes};\nuse std::collections::HashMap;\nuse std::env;\n\nconst ",
		";\nconst SECOND: &str = \">\"; // the end\n\n#[derive(",
		"}\n\nfn main() {",
	} {
		if !strings.Contains(got, want) {
			t.Errorf("missing %q in\n%s", want, got)
		}
	}
}

func TestPlainGoNotice(t *testing.T) {
	files := plainPrograms(t, "files")
	values := plainPrograms(t, "values")
	for _, sample := range []struct {
		source string
		notice bool
	}{{files["lines"], false}, {values["growth"], true}, {values["ascii_names"], false}} {
		out := filepath.Join(t.TempDir(), "out")
		if _, err := printedBy(t, func() error {
			return writeProgram(sample.source, out, nil, []string{runtime.GOOS + "/" + runtime.GOARCH}, false)
		}); err != nil {
			t.Fatal(err)
		}
		written := readTree(t, out)
		if (written["go-license.txt"] == string(goLicense)) != sample.notice {
			t.Errorf("unexpected Go notice for %s", sample.source)
		}
	}
}

func TestAPlainProgramSaysWhatItLeavesOut(t *testing.T) {
	main, err := os.ReadFile("testdata/plain/files/reused_error/main.go")
	if err != nil {
		t.Fatal(err)
	}
	module := writeModule(t, map[string]string{"go.mod": "module program\n\ngo 1.27\n", "main.go": string(main)})
	printed, err := printedBy(t, func() error {
		return writeProgram(module, filepath.Join(t.TempDir(), "out"), nil, []string{"linux/amd64"}, false)
	})
	if err != nil {
		t.Fatal(printed, err)
	}
	want := "Go code left out: main.go:45: if err != nil is never true here, because err was last set on line 37 and tested right after\n"
	if !strings.Contains(printed, want) {
		t.Errorf("printed %q without %q", printed, want)
	}
}

func TestWhatOneSystemLeavesOutIsSaidOnce(t *testing.T) {
	work := func(again string) string {
		return "package main\n\nimport (\n\t\"fmt\"\n\t\"os\"\n)\n\nfunc work() {\n\terr := os.Remove(\"none\")\n\tif err != nil {\n\t\tfmt.Println(err)\n\t\treturn\n\t}\n" + again + "\tfmt.Println(\"done\")\n}\n"
	}
	again := "\tif err != nil {\n\t\treturn\n\t}\n"
	for _, test := range []struct {
		files map[string]string
		said  []string
	}{
		{map[string]string{"work.go": work(again)}, []string{"work.go:14: "}},
		{map[string]string{"work_windows.go": work(again), "work_linux.go": work("")}, []string{"work_windows.go:14: "}},
		{map[string]string{"work_windows.go": work(again), "work_linux.go": work(again)}, []string{"work_linux.go:14: ", "work_windows.go:14: "}},
	} {
		test.files["go.mod"] = "module program\n\ngo 1.27\n"
		test.files["main.go"] = "package main\n\nfunc main() {\n\twork()\n}\n"
		module := writeModule(t, test.files)
		printed, err := printedBy(t, func() error {
			return writeProgram(module, filepath.Join(t.TempDir(), "out"), nil, []string{"linux/amd64", "windows/amd64"}, false)
		})
		if err != nil {
			t.Fatal(printed, err)
		}
		if strings.Count(printed, "Go code left out: ") != len(test.said) {
			t.Errorf("not said once each: %q", printed)
		}
		for _, place := range test.said {
			if !strings.Contains(printed, "Go code left out: "+place) {
				t.Errorf("nothing about %s in %q", place, printed)
			}
		}
	}
}
