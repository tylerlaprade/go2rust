package main

import (
	"bytes"
	"encoding/json"
	"errors"
	"flag"
	"fmt"
	"io"
	"io/fs"
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
	"slices"
	"strings"
	"time"

	"go2rust/tools/internal/host"
)

const (
	programs   = "tools/program-size/programs"
	countedFor = "x86_64-unknown-linux-gnu"
	target     = "rust"
)

func main() {
	build := flag.Bool("build", false, "also build each program from nothing, run it, and measure the build's time and the program's size")
	against := flag.String("against", "", "the commit whose translator the numbers are compared with (default: where this branch left origin/master, or on master the commit before)")
	jobs := flag.Int("jobs", runtime.NumCPU(), "cargo and go build jobs")
	work := flag.String("work", filepath.Join(os.TempDir(), "go2rust-program-size"), "where translations and builds are kept")
	flag.Parse()

	problems, err := check(*work, *against, *build, *jobs)
	if err != nil {
		fmt.Fprintln(os.Stderr, "program-size:", err)
		os.Exit(1)
	}
	for _, problem := range problems {
		fmt.Println(problem)
	}
	if len(problems) > 0 {
		os.Exit(1)
	}
}

func check(work, against string, build bool, jobs int) ([]string, error) {
	root, err := exec.Command("git", "rev-parse", "--show-toplevel").Output()
	if err != nil {
		return nil, fmt.Errorf("find the repository: %w", err)
	}
	if err := os.Chdir(strings.TrimSpace(string(root))); err != nil {
		return nil, err
	}
	if work, err = filepath.Abs(work); err != nil {
		return nil, err
	}
	if against == "" {
		if against, err = commitBefore(); err != nil {
			return nil, err
		}
	}
	translator := filepath.Join(work, "now", host.Executable("go2rust"))
	if _, err := output("", nil, "go", "build", "-o", translator, "./cmd/go2rust"); err != nil {
		return nil, err
	}
	earlier, err := translatorAt(against, filepath.Join(work, "before"))
	if err != nil {
		return nil, err
	}
	entries, err := os.ReadDir(programs)
	if err != nil {
		return nil, err
	}
	var rows []row
	var problems []string
	before, now := map[string]sizes{}, map[string]sizes{}
	for _, entry := range entries {
		p := program{source: filepath.Join(programs, entry.Name()), out: filepath.Join(work, "now", "out", entry.Name())}
		old := program{source: p.source, out: filepath.Join(work, "before", "out", entry.Name())}
		r := row{name: entry.Name()}
		if r.rust, err = p.translate(translator); err != nil {
			return nil, err
		}
		if r.before, err = old.translate(earlier); err != nil {
			return nil, fmt.Errorf("with the translator of %s: %w", against, err)
		}
		if r.golang, err = p.goSizes(); err != nil {
			return nil, err
		}
		if build {
			if r.golang.ProgramBytes, r.goBuild, err = p.buildGo(filepath.Join(work, "build"), jobs); err != nil {
				return nil, err
			}
			if r.before.ProgramBytes, _, err = old.build(filepath.Join(work, "build"), jobs); err != nil {
				return nil, fmt.Errorf("with the translator of %s: %w", against, err)
			}
			if r.rust.ProgramBytes, r.rustBuild, err = p.build(filepath.Join(work, "build"), jobs); err != nil {
				return nil, err
			}
		}
		differs, err := p.differsFromTarget()
		if err != nil {
			return nil, err
		}
		problems = append(problems, r.judge(differs)...)
		rows = append(rows, r)
		before[r.name], now[r.name] = r.before, r.rust
	}
	fmt.Print(table(rows, build))
	return append(problems, worse(before, now)...), nil
}

func commitBefore() (string, error) {
	left, err := output("", nil, "git", "merge-base", "HEAD", "origin/master")
	if err != nil {
		return "", err
	}
	head, err := output("", nil, "git", "rev-parse", "HEAD")
	if err != nil {
		return "", err
	}
	if bytes.Equal(left, head) {
		return "HEAD^", nil
	}
	return strings.TrimSpace(string(left)), nil
}

func translatorAt(commit, work string) (string, error) {
	source := filepath.Join(work, "source")
	if err := os.RemoveAll(source); err != nil {
		return "", err
	}
	if err := os.MkdirAll(source, 0o755); err != nil {
		return "", err
	}
	archive := filepath.Join(work, "source.tar")
	if _, err := output("", nil, "git", "archive", "--output", archive, commit); err != nil {
		return "", err
	}
	if _, err := output("", nil, "tar", "-xf", archive, "-C", source); err != nil {
		return "", err
	}
	translator := filepath.Join(work, host.Executable("go2rust"))
	_, err := output(source, nil, "go", "build", "-o", translator, "./cmd/go2rust")
	return translator, err
}

type program struct {
	source, out string
}

func (p program) translate(translator string) (sizes, error) {
	if err := os.RemoveAll(p.out); err != nil {
		return sizes{}, err
	}
	if _, err := output("", nil, translator, p.source, p.out); err != nil {
		return sizes{}, err
	}
	return p.rustSizes()
}

func (p program) rustSizes() (sizes, error) {
	vendor := filepath.Join(p.out, "vendor")
	var s sizes
	source, err := filepath.Abs(p.source)
	if err != nil {
		return s, err
	}
	err = filepath.WalkDir(p.out, func(path string, entry fs.DirEntry, err error) error {
		if err != nil || entry.IsDir() {
			return err
		}
		text, err := os.ReadFile(path)
		if err != nil {
			return err
		}
		s.FolderBytes += len(bytes.ReplaceAll(text, []byte(source), []byte(filepath.ToSlash(p.source))))
		switch {
		case path == filepath.Join(p.out, "Cargo.toml"):
			s.ManifestLines = lines(text)
		case filepath.Ext(path) != ".rs":
		case strings.HasPrefix(path, vendor+string(filepath.Separator)):
			s.LibraryLines += lines(text)
		default:
			s.OwnLines += lines(text)
		}
		return nil
	})
	if err != nil {
		return s, err
	}
	if s.DownloadedLines, err = p.downloadedLines(); err != nil {
		return s, err
	}
	crates, err := p.crates(countedFor)
	s.Crates = len(crates)
	return s, err
}

func (p program) crates(system string) ([]string, error) {
	tree, err := output(p.out, nil, "cargo", "tree", "--edges", "normal,build", "--target", system, "--prefix", "none", "--format", "{p}", "--no-dedupe")
	return slices.Compact(slices.Sorted(strings.Lines(string(tree)))), err
}

func (p program) downloadedLines() (total [len(systems)]int, err error) {
	listed, err := output(p.out, nil, "cargo", "metadata", "--format-version", "1")
	if err != nil {
		return total, err
	}
	var all struct {
		Packages []struct {
			Name, Version string
			Source        *string
			ManifestPath  string `json:"manifest_path"`
		}
	}
	if err := json.Unmarshal(listed, &all); err != nil {
		return total, err
	}
	sourceLines := map[string]int{}
	for _, crate := range all.Packages {
		if crate.Source == nil {
			continue
		}
		err := filepath.WalkDir(filepath.Dir(crate.ManifestPath), func(path string, entry fs.DirEntry, err error) error {
			if err != nil || entry.IsDir() || filepath.Ext(path) != ".rs" {
				return err
			}
			text, err := os.ReadFile(path)
			sourceLines[crate.Name+" v"+crate.Version] += lines(text)
			return err
		})
		if err != nil {
			return total, err
		}
	}
	for i, system := range systems {
		crates, err := p.crates(system.target)
		if err != nil {
			return total, err
		}
		for _, crate := range crates {
			if named := strings.Fields(crate); len(named) >= 2 {
				total[i] += sourceLines[named[0]+" "+named[1]]
			}
		}
	}
	return total, nil
}

func (p program) goSizes() (sizes, error) {
	var s sizes
	err := filepath.WalkDir(p.source, func(path string, entry fs.DirEntry, err error) error {
		if err == nil && path == filepath.Join(p.source, target) {
			return fs.SkipDir
		}
		if err != nil || entry.IsDir() {
			return err
		}
		text, err := os.ReadFile(path)
		if err != nil {
			return err
		}
		s.FolderBytes += len(text)
		switch filepath.Ext(path) {
		case ".mod":
			s.ManifestLines = lines(text)
		case ".go":
			s.OwnLines += lines(text)
		}
		return nil
	})
	if err != nil {
		return s, err
	}
	listed, err := output(p.source, []string{"GOOS=linux", "GOARCH=amd64", "CGO_ENABLED=0"}, "go", "list", "-deps", "-json=Dir,GoFiles,Standard", ".")
	if err != nil {
		return s, err
	}
	for decoder := json.NewDecoder(bytes.NewReader(listed)); ; {
		var listed struct {
			Dir      string
			GoFiles  []string
			Standard bool
		}
		if err := decoder.Decode(&listed); errors.Is(err, io.EOF) {
			return s, nil
		} else if err != nil {
			return s, err
		}
		s.Crates++
		if !listed.Standard {
			continue
		}
		for _, name := range listed.GoFiles {
			text, err := os.ReadFile(filepath.Join(listed.Dir, name))
			if err != nil {
				return s, err
			}
			s.LibraryLines += lines(text)
		}
	}
}

func (p program) buildGo(work string, jobs int) (int, time.Duration, error) {
	if err := os.RemoveAll(work); err != nil {
		return 0, 0, err
	}
	if err := os.MkdirAll(work, 0o755); err != nil {
		return 0, 0, err
	}
	built := filepath.Join(work, host.Executable("go"))
	started := time.Now()
	if _, err := output(p.source, []string{"GOCACHE=" + filepath.Join(work, "go-cache"), "CGO_ENABLED=0"}, "go", "build", "-p", fmt.Sprint(jobs), "-o", built, "."); err != nil {
		return 0, 0, err
	}
	took := time.Since(started)
	size, err := fileSize(built)
	return size, took, err
}

func (p program) build(work string, jobs int) (int, time.Duration, error) {
	target := filepath.Join(work, "target")
	if err := os.RemoveAll(target); err != nil {
		return 0, 0, err
	}
	started := time.Now()
	if _, err := output(p.out, []string{"CARGO_TARGET_DIR=" + target}, "cargo", "build", "--quiet", "--release", "--jobs", fmt.Sprint(jobs)); err != nil {
		return 0, 0, err
	}
	took := time.Since(started)
	module, err := output(p.source, nil, "go", "list", "-m")
	if err != nil {
		return 0, 0, err
	}
	built := filepath.Join(target, "release", host.Executable(strings.TrimSpace(string(module))))
	fromGo, err := output("", nil, filepath.Join(work, host.Executable("go")))
	if err != nil {
		return 0, 0, err
	}
	fromRust, err := output("", nil, built)
	if err != nil {
		return 0, 0, err
	}
	if !bytes.Equal(fromGo, fromRust) {
		return 0, 0, fmt.Errorf("%s: its Rust prints %q where Go prints %q", p.source, fromRust, fromGo)
	}
	size, err := fileSize(built)
	return size, took, err
}

func fileSize(path string) (int, error) {
	info, err := os.Stat(path)
	if err != nil {
		return 0, err
	}
	return int(info.Size()), nil
}

func output(dir string, env []string, name string, args ...string) ([]byte, error) {
	cmd := exec.Command(name, args...)
	cmd.Dir = dir
	cmd.Env = append(cmd.Environ(), env...)
	out, err := cmd.Output()
	if err != nil {
		var stopped *exec.ExitError
		if errors.As(err, &stopped) {
			return nil, fmt.Errorf("%s: %w\n%s%s", strings.Join(cmd.Args, " "), err, out, stopped.Stderr)
		}
		return nil, fmt.Errorf("%s: %w", strings.Join(cmd.Args, " "), err)
	}
	return out, nil
}

func lines(text []byte) int {
	count := bytes.Count(text, []byte("\n"))
	if len(text) > 0 && !bytes.HasSuffix(text, []byte("\n")) {
		count++
	}
	return count
}
