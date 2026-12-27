package main

import (
	"encoding/json"
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"slices"
	"strings"
	"testing"

	"go2rust/tools/internal/host"
)

const importer = `package main

import (
	"math/bits"
	"strconv"
	"unicode/utf8"
)

func main() {
	println(bits.OnesCount(255), utf8.RuneLen('é'), strconv.Quote("é"))
}
`

var ours, theirs string

func TestMain(m *testing.M) {
	if filepath.Base(os.Args[0]) == host.Executable("rustfmt") {
		if err := format(); err != nil {
			fmt.Fprintln(os.Stderr, err)
			os.Exit(1)
		}
		return
	}
	os.Exit(withTranslators(m.Run))
}

func withTranslators(run func() int) int {
	dir, err := os.MkdirTemp("", "fresh-crates-test")
	if err != nil {
		fmt.Fprintln(os.Stderr, err)
		return 1
	}
	defer os.RemoveAll(dir)
	ours, theirs = filepath.Join(dir, host.Executable("go2rust-rules")), filepath.Join(dir, host.Executable("another-go2rust-rules"))
	if err := buildBoth(dir); err != nil {
		fmt.Fprintln(os.Stderr, err)
		return 1
	}
	return run()
}

func buildBoth(dir string) error {
	repository, err := filepath.Abs("../..")
	if err != nil {
		return err
	}
	source := filepath.Join(repository, "rules", "emitter.go")
	text, err := os.ReadFile(source)
	if err != nil {
		return err
	}
	const line = "Translated from Go by go2rust."
	if !strings.Contains(string(text), line) {
		return fmt.Errorf("%s does not write %q", source, line)
	}
	changed := filepath.Join(dir, "emitter.go")
	if err := os.WriteFile(changed, []byte(strings.Replace(string(text), line, "Translated from Go by another go2rust.", 1)), 0o644); err != nil {
		return err
	}
	overlay, err := json.Marshal(map[string]any{"Replace": map[string]string{source: changed}})
	if err != nil {
		return err
	}
	if err := os.WriteFile(filepath.Join(dir, "overlay.json"), overlay, 0o644); err != nil {
		return err
	}
	if err := buildTranslator(repository, ours); err != nil {
		return err
	}
	return buildTranslator(repository, theirs, "-overlay", filepath.Join(dir, "overlay.json"))
}

type scene struct {
	t           *testing.T
	dir         string
	program     string
	translation translation
}

func newScene(t *testing.T) *scene {
	t.Helper()
	runtime, err := filepath.Abs("../../rt")
	if err != nil {
		t.Fatal(err)
	}
	dir, err := filepath.EvalSymlinks(t.TempDir())
	if err != nil {
		t.Fatal(err)
	}
	s := &scene{t: t, dir: dir, program: filepath.Join(dir, "program")}
	s.write("program/go.mod", "module program\n\ngo 1.24\n", 0o644)
	s.write("program/main.go", importer, 0o644)
	s.translation = translation{translator: ours, runtime: runtime, targets: "linux/amd64"}
	return s
}

func (s *scene) write(name, text string, mode os.FileMode) string {
	s.t.Helper()
	path := filepath.Join(s.dir, name)
	if err := os.MkdirAll(filepath.Dir(path), 0o755); err != nil {
		s.t.Fatal(err)
	}
	if err := os.WriteFile(path, []byte(text), mode); err != nil {
		s.t.Fatal(err)
	}
	return path
}

func (s *scene) replace(path, from, to string) {
	s.t.Helper()
	text, err := os.ReadFile(path)
	if err != nil {
		s.t.Fatal(err)
	}
	if !strings.Contains(string(text), from) {
		s.t.Fatalf("%s does not have %q", path, from)
	}
	if err := os.WriteFile(path, []byte(strings.Replace(string(text), from, to, 1)), 0o644); err != nil {
		s.t.Fatal(err)
	}
}

func (s *scene) copyTree(from, name string) string {
	s.t.Helper()
	to := filepath.Join(s.dir, name)
	if err := os.CopyFS(to, os.DirFS(from)); err != nil {
		s.t.Fatalf("copy %s: %v", from, err)
	}
	return to
}

func (s *scene) rustfmt(mode string) {
	s.t.Helper()
	executable, err := os.Executable()
	if err != nil {
		s.t.Fatal(err)
	}
	binary, err := os.ReadFile(executable)
	if err != nil {
		s.t.Fatal(err)
	}
	path := s.write(host.Executable("rustfmt/rustfmt"), string(binary), 0o755)
	s.translation.environment = append(s.translation.environment,
		"PATH="+filepath.Dir(path)+string(os.PathListSeparator)+os.Getenv("PATH"),
		"TEST_FORMATTER="+mode,
		"REAL_FORMATTER="+s.realRustfmt())
}

func (s *scene) realRustfmt() string {
	s.t.Helper()
	path, err := exec.LookPath("rustfmt")
	if err != nil {
		s.t.Fatal(err)
	}
	return path
}

func (s *scene) translate(place string) tree {
	s.t.Helper()
	dir := filepath.Join(s.dir, place)
	if err := s.translation.run(s.program, filepath.Join(dir, "cache"), filepath.Join(dir, "out")); err != nil {
		s.t.Fatal(err)
	}
	files, err := readTree(dir)
	if err != nil {
		s.t.Fatal(err)
	}
	return files
}

func (s *scene) wantFresh(before tree, changesTheRust bool) {
	s.t.Helper()
	warm, fresh := s.translate("warm"), s.translate("fresh")
	if changed := len(differences(before, fresh)) > 0; changed != changesTheRust {
		s.t.Fatalf("a fresh translation differs from the first one: %v, want %v, so this test shows nothing", changed, changesTheRust)
	}
	report(s.t, differences(warm, fresh))
}

func report(t *testing.T, problems []string) {
	t.Helper()
	if len(problems) > 0 {
		t.Errorf("%d stale files, such as\n%s", len(problems), strings.Join(problems[:min(len(problems), mostShown)], "\n"))
	}
}

func TestAChangedInputIsTranslatedAgain(t *testing.T) {
	goInstallation := func(s *scene) string {
		out, err := exec.Command("go", "env", "GOROOT").Output()
		if err != nil {
			s.t.Fatal(err)
		}
		root := s.copyTree(strings.TrimSpace(string(out)), "goroot")
		s.translation.environment = []string{"GOROOT=" + root, "GOTOOLCHAIN=local", "PATH=" + filepath.Join(root, "bin") + string(os.PathListSeparator) + os.Getenv("PATH")}
		return root
	}
	for name, input := range map[string]struct{ prepare, change func(s *scene) }{
		"the translator": {change: func(s *scene) {
			s.translation.translator = theirs
		}},
		"a Go source file": {
			prepare: func(s *scene) { goInstallation(s) },
			change: func(s *scene) {
				s.replace(filepath.Join(s.dir, "goroot/src/unicode/utf8/utf8.go"), "func RuneLen(r rune) int {\n", "func RuneLen(r rune) int {\n\tr = r + 0\n")
			},
		},
		"a constant other packages use": {
			prepare: func(s *scene) { goInstallation(s) },
			change: func(s *scene) {
				s.replace(filepath.Join(s.dir, "goroot/src/unicode/utf8/utf8.go"), "RuneSelf  = 0x80", "RuneSelf  = 0x7f")
			},
		},
		"the Go installation's folder": {
			prepare: func(s *scene) { goInstallation(s) },
			change: func(s *scene) {
				if err := os.Rename(filepath.Join(s.dir, "goroot"), filepath.Join(s.dir, "moved")); err != nil {
					s.t.Fatal(err)
				}
				for i, setting := range s.translation.environment {
					s.translation.environment[i] = strings.ReplaceAll(setting, filepath.Join(s.dir, "goroot"), filepath.Join(s.dir, "moved"))
				}
			},
		},
		"the targets": {
			prepare: func(s *scene) { s.translation.targets = "linux/amd64,darwin/arm64" },
			change:  func(s *scene) { s.translation.targets = "darwin/arm64,linux/amd64" },
		},
		"the runtime's folder": {change: func(s *scene) {
			s.translation.runtime = s.copyTree(s.translation.runtime, "rt")
		}},
		"the runtime's adapters": {
			prepare: func(s *scene) { s.translation.runtime = s.copyTree(s.translation.runtime, "rt") },
			change: func(s *scene) {
				s.write("rt/adapters/unicode/utf8.rs", "", 0o644)
			},
		},
		"rustfmt's version": {change: func(s *scene) {
			s.rustfmt("different version")
		}},
	} {
		t.Run(name, func(t *testing.T) {
			t.Parallel()
			s := newScene(t)
			if input.prepare != nil {
				input.prepare(s)
			}
			before := s.translate("warm")
			input.change(s)
			s.wantFresh(before, true)
		})
	}
}

func TestACrateLeftUnformattedIsFormattedLater(t *testing.T) {
	for name, mode := range map[string]string{
		"rustfmt fails":            "fail",
		"rustfmt is not installed": "",
	} {
		t.Run(name, func(t *testing.T) {
			t.Parallel()
			s := newScene(t)
			if mode == "" {
				root, err := exec.Command("go", "env", "GOROOT").Output()
				if err != nil {
					t.Fatal(err)
				}
				s.translation.environment = []string{"PATH=" + s.onlyGo(), "GOROOT=" + strings.TrimSpace(string(root)), "GOTOOLCHAIN=local"}
			} else {
				s.rustfmt(mode)
			}
			before := s.translate("warm")
			s.translation.environment = nil
			s.wantFresh(before, true)
		})
	}
}

func (s *scene) onlyGo() string {
	s.t.Helper()
	path, err := exec.LookPath("go")
	if err != nil {
		s.t.Fatal(err)
	}
	link := filepath.Join(s.dir, "only-go", host.Executable("go"))
	if err := os.Mkdir(filepath.Dir(link), 0o755); err != nil {
		s.t.Fatal(err)
	}
	binary, err := os.ReadFile(path)
	if err != nil {
		s.t.Fatal(err)
	}
	if err := os.WriteFile(link, binary, 0o755); err != nil {
		s.t.Fatal(err)
	}
	return filepath.Dir(link)
}

func TestADamagedCrateIsWrittenAgain(t *testing.T) {
	t.Parallel()
	s := newScene(t)
	before := s.translate("warm")
	damaged := map[string]bool{}
	damages := []func(path string) error{
		os.Remove,
		func(path string) error { return os.WriteFile(path, []byte("damaged"), 0o644) },
		func(path string) error { return os.Truncate(path, 10) },
	}
	for _, name := range []string{"types.rs", "types.lines", "*_go.rs", "*_go.lines", "lib.rs", "Cargo.toml"} {
		files, err := filepath.Glob(filepath.Join(s.dir, "warm", "cache", "*", "*", name))
		if err != nil {
			t.Fatal(err)
		}
		for _, damage := range damages {
			for len(files) > 0 && damaged[filepath.Dir(files[0])] {
				files = files[1:]
			}
			if len(files) == 0 {
				t.Fatalf("too few distinct crates with %s to test each kind of damage", name)
			}
			if err := damage(files[0]); err != nil {
				t.Fatal(err)
			}
			damaged[filepath.Dir(files[0])] = true
		}
	}
	s.wantFresh(before, false)
}

func TestTwoTranslatorsAtOnceLeaveNoMixedCrate(t *testing.T) {
	t.Parallel()
	s := newScene(t)
	first := s.translation
	second := s.translation
	second.translator = theirs
	cache := filepath.Join(s.dir, "warm", "cache")
	secondCommand := second.command(s.program, cache, filepath.Join(s.dir, "second-out"))
	args, err := json.Marshal(secondCommand.Args)
	if err != nil {
		t.Fatal(err)
	}
	s.rustfmt("second translator")
	s.translation.environment = append(s.translation.environment, "SECOND_COMMAND="+string(args), "ORIGINAL_PATH="+os.Getenv("PATH"), "SCENE="+s.dir)
	s.translate("warm")
	if _, err := os.Stat(filepath.Join(s.dir, "finished")); err != nil {
		t.Fatalf("second translator did not finish: %v", err)
	}
	for name, translation := range map[string]translation{"first": first, "second": second} {
		both := s.copyTree(filepath.Join(s.dir, "warm"), name)
		s.translation = translation
		kept := s.translate(filepath.Base(both))
		fresh := s.translate(name + "-fresh")
		if problems := differences(kept, fresh); len(problems) > 0 {
			t.Errorf("translating again with the %s translator:", name)
			report(t, problems)
		}
	}
}

func TestFourTargetsTakeLittleMoreMemoryThanTwo(t *testing.T) {
	const mostTimesTheMemoryOfTwo = 1.4
	program, err := filepath.Abs("../../tests/XFAIL/http_client")
	if err != nil {
		t.Fatal(err)
	}
	s := newScene(t)
	peak := func(targets []string) float64 {
		s.translation.targets = strings.Join(targets, ",")
		dir := filepath.Join(s.dir, fmt.Sprint(len(targets)))
		cmd := s.translation.command(program, filepath.Join(dir, "cache"), filepath.Join(dir, "out"))
		cmd.Stderr = os.Stderr
		most, err := peakMemory(cmd)
		if err != nil {
			t.Fatal(err)
		}
		if most <= 0 {
			t.Fatal("the OS reported no peak memory usage")
		}
		return float64(most)
	}
	two := peak(everyTarget[2:4])
	for _, n := range slices.Compact([]int{4, len(everyTarget)}) {
		most := peak(everyTarget[:n])
		t.Logf("%d targets take %.2f times the memory of two", n, most/two)
		if most > mostTimesTheMemoryOfTwo*two {
			t.Errorf("%d targets take %.2f times the memory of two, more than %.1f", n, most/two, mostTimesTheMemoryOfTwo)
		}
	}
}

func TestCratesForFewerSystemsAreComparedWithTheirOwn(t *testing.T) {
	t.Parallel()
	s := newScene(t)
	cache := filepath.Join(s.dir, "used")
	fewer := "go-darwin_arm64-linux_amd64"
	for _, targets := range []string{strings.Join(everyTarget, ","), "darwin/arm64,linux/amd64"} {
		s.translation.targets = targets
		if err := s.translation.run(s.program, cache, filepath.Join(s.dir, "used-out")); err != nil {
			t.Fatal(err)
		}
	}
	check := func() []string {
		problems, err := s.translation.checkUsed(cache, filepath.Join(t.TempDir(), "work"))
		if err != nil {
			t.Fatal(err)
		}
		return problems
	}
	if problems := check(); len(problems) > 0 {
		report(t, problems)
	}
	crates, err := filepath.Glob(filepath.Join(cache, fewer, "go_*", "lib.rs"))
	if err != nil || len(crates) == 0 {
		t.Fatalf("no crates in %s: %v", fewer, err)
	}
	if err := os.WriteFile(crates[0], []byte("damaged"), 0o644); err != nil {
		t.Fatal(err)
	}
	damaged, err := filepath.Rel(cache, crates[0])
	if err != nil {
		t.Fatal(err)
	}
	if problems := check(); len(problems) != 1 || !strings.HasPrefix(problems[0], damaged+" is not what a fresh translation writes") {
		t.Errorf("the check of a damaged %s found %q", damaged, problems)
	}
}

func TestAFolderSaysWhichTargetsItsCratesAreFor(t *testing.T) {
	for folder, want := range map[string]string{
		"go":                          strings.Join(everyTarget, ","),
		"go-linux_amd64":              "linux/amd64",
		"go-darwin_arm64-linux_amd64": "darwin/arm64,linux/amd64",
		"go-plan9_amd64":              "",
		"go-tags_0a1b2c":              "",
		"other":                       "",
	} {
		targets, err := targetsOf(folder)
		if got := strings.Join(targets, ","); got != want || (err != nil) != (want == "") {
			t.Errorf("%s is for %q, %v; want %q", folder, got, err, want)
		}
	}
}

func TestDifferencesNamesEveryKindOfDifference(t *testing.T) {
	fresh := tree{"a": []byte("1\n2\n"), "b": []byte("x"), "c": []byte("y")}
	kept := tree{"a": []byte("1\n3\n"), "c": []byte("y"), "d": []byte("z")}
	found := strings.Join(differences(kept, fresh), "\n")
	for _, want := range []string{`a is not what a fresh translation writes: line 2 is "3", want "2"`, "b is missing", "d is not in a fresh translation"} {
		if !strings.Contains(found, want) {
			t.Errorf("no %q in:\n%s", want, found)
		}
	}
	if strings.Contains(found, "c ") || len(differences(fresh, fresh)) > 0 {
		t.Errorf("the same file counts as a difference:\n%s", found)
	}
}
