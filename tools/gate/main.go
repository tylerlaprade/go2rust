package main

import (
	"bytes"
	"errors"
	"flag"
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
	"strings"
)

func main() {
	repo := flag.String("repo", ".", "the repository that holds the commits")
	commit := flag.String("commit", "HEAD", "the commit to judge")
	against := flag.String("against", "", "the commit it is compared with (default: its parent)")
	only := flag.String("only", "", "judge only these everyday programs, separated by commas")
	shard := flag.String("shard", "0/1", "which part of the programs to judge, as part/parts, counted from 0")
	plan := flag.Bool("scope", false, "classify all changes in the landing without running the translator")
	mixed := flag.Bool("mixed", false, "in place of judging, name each commit since -against that changes both the gate and what it judges")
	fixtures := flag.Bool("fixtures", false, "judge the fixtures in tests/ in place of the everyday programs: none that was right without a library may gain one, and sizes are only reported")
	list := flag.String("verdicts", "", "in place of one commit, judge every commit in this file and compare with the verdict beside it")
	approval := flag.String("approval", "", "add the line approval=true to this file if the change makes a program larger")
	jobs := flag.Int("jobs", runtime.NumCPU(), "cargo jobs, and how many programs are translated at once")
	work := flag.String("work", filepath.Join(os.TempDir(), "go2rust-gate"), "where translations and builds are kept")
	flag.Parse()
	if *plan {
		kind, err := (&gate{repo: *repo}).plan(*against, *commit)
		if err != nil {
			fmt.Fprintln(os.Stderr, "gate:", err)
			os.Exit(1)
		}
		fmt.Println(kind)
		return
	}

	if err := judged(*repo, *work, *commit, *against, *list, *approval, *mixed, *fixtures, *jobs, selection{only: *only, shard: *shard}); err != nil {
		fmt.Fprintln(os.Stderr, "gate:", err)
		os.Exit(1)
	}
}

func judged(repo, work, commit, against, list, approval string, mixed, fixtures bool, jobs int, chosen selection) error {
	g, err := newGate(repo, work, jobs)
	if err != nil {
		return err
	}
	if list != "" {
		return g.checkVerdicts(list)
	}
	if against == "" {
		against = commit + "^"
	}
	if mixed {
		problems, err := g.mixedCommits(against, commit)
		return errors.Join(err, verdict{problems: problems}.refusal())
	}
	if fixtures {
		table, problems, err := g.judgeFixtures(commit, against, chosen)
		fmt.Print(table)
		return errors.Join(err, verdict{problems: problems}.refusal())
	}
	text, err := os.ReadFile(filepath.Join(g.source, libraryLimits))
	if err != nil {
		return err
	}
	limits, err := limitsIn(string(text))
	if err != nil {
		return err
	}
	result, err := g.judge(commit, against, chosen, limits)
	if err != nil {
		return err
	}
	fmt.Print(result.table())
	if approval != "" && len(result.growth) > 0 {
		file, err := os.OpenFile(approval, os.O_APPEND|os.O_CREATE|os.O_WRONLY, 0o644)
		if err != nil {
			return err
		}
		_, err = file.WriteString("approval=true\n")
		if err := errors.Join(err, file.Close()); err != nil {
			return err
		}
	}
	return result.refusal()
}

type gate struct {
	repo, work, source, counter, truth string
	jobs                               int
}

func newGate(repo, work string, jobs int) (*gate, error) {
	repo, err := filepath.Abs(repo)
	if err != nil {
		return nil, err
	}
	if work, err = filepath.Abs(work); err != nil {
		return nil, err
	}
	source, err := run(command{name: "go", args: []string{"list", "-m", "-f", "{{.Dir}}"}})
	if err != nil {
		return nil, err
	}
	root := strings.TrimSpace(string(source))
	target := filepath.Join(work, "count")
	if _, err := run(command{
		dir:  filepath.Join(root, "tools", "gate", "count"),
		env:  []string{"CARGO_TARGET_DIR=" + target},
		name: "cargo", args: []string{"build", "--quiet", "--release", "--locked"},
	}); err != nil {
		return nil, err
	}
	return &gate{repo: repo, work: work, source: root, counter: filepath.Join(target, "release", executable("count")), jobs: jobs}, nil
}

func executable(name string) string {
	if runtime.GOOS == "windows" {
		return name + ".exe"
	}
	return name
}

type command struct {
	dir  string
	env  []string
	name string
	args []string
}

func run(c command) ([]byte, error) {
	cmd := exec.Command(c.name, c.args...)
	cmd.Dir = c.dir
	cmd.Env = append(cmd.Environ(), c.env...)
	var complaints bytes.Buffer
	cmd.Stderr = &complaints
	out, err := cmd.Output()
	if err != nil {
		return out, &failure{strings.Join(append([]string{filepath.Base(c.name)}, c.args...), " "), complaints.String(), err}
	}
	return out, nil
}

type failure struct {
	command, complaints string
	err                 error
}

func (f *failure) Error() string {
	return fmt.Sprintf("%s: %v\n%s", f.command, f.err, lastLines(f.complaints, 20))
}

func (f *failure) Unwrap() error { return f.err }

func lastLines(text string, most int) string {
	all := strings.Split(strings.TrimRight(text, "\n"), "\n")
	return strings.Join(all[max(0, len(all)-most):], "\n")
}

func (g *gate) git(args ...string) (string, error) {
	out, err := run(command{dir: g.repo, name: "git", args: args})
	return strings.TrimSpace(string(out)), err
}

func (g *gate) extract(commit, to string) error {
	if err := os.RemoveAll(to); err != nil {
		return err
	}
	if err := os.MkdirAll(to, 0o755); err != nil {
		return err
	}
	archive := to + ".tar"
	if _, err := g.git("archive", "-o", archive, commit); err != nil {
		return err
	}
	_, err := run(command{name: "tar", args: []string{"-xmf", archive, "-C", to}})
	return errors.Join(err, os.Remove(archive))
}
