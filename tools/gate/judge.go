package main

import (
	"bytes"
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"regexp"
	"runtime"
	"strings"
	"sync"
	"time"
)

type verdict struct {
	commit, against string
	rows            []row
	problems        []string
	growth          []string
	took            []string
}

type row struct {
	name        string
	behavior    string
	complaint   string
	before, now size
	measured    bool
}

func (v verdict) refusal() error {
	if len(v.problems) == 0 {
		return nil
	}
	return errors.New("refused:\n" + strings.Join(v.problems, "\n"))
}

const helloWorld = "handwritten/1hello"

func (g *gate) judge(commit, against string, chosen selection, limits map[string]int) (verdict, error) {
	v := verdict{commit: commit, against: against}
	started := time.Now()
	step := func(what string) {
		v.took = append(v.took, fmt.Sprintf("%s %s", what, time.Since(started).Round(time.Second)))
		started = time.Now()
	}
	var err error
	if v.problems, err = g.mixedCommits(against, commit); err != nil {
		return v, err
	}
	before, err := g.translatorAt(against, "before")
	if err != nil {
		return v, err
	}
	now, err := g.translatorAt(commit, "now")
	if err != nil {
		return v, err
	}
	step("building both translators")
	all, problems, err := everydayOf(g.source, before.source, now.source)
	if err != nil {
		return v, err
	}
	v.problems = append(v.problems, problems...)
	if all, err = chosen.of(all); err != nil {
		return v, err
	}
	both := before.writesOwnLibraries() && now.writesOwnLibraries()
	before.standalone, now.standalone = both, both
	failedBefore, failedNow := g.translateAll(before, all), g.translateAll(now, all)
	step("translating")
	inGo, err := g.buildAllGo(all)
	if err != nil {
		return v, err
	}
	step("building and running Go")
	for i, p := range all {
		limit, limited := limits[p.name]
		if limits == nil {
			limit = math.MaxInt
		} else if !limited {
			limit = 0
		}
		r, problem, grown, err := g.judgeProgram(before, now, p, &inGo[i], failedBefore[p.name], failedNow[p.name], limit)
		if err != nil {
			return v, fmt.Errorf("%s: %w", p.name, err)
		}
		v.rows = append(v.rows, r)
		if problem != "" {
			v.problems = append(v.problems, p.name+": "+problem)
		}
		v.grew(p.name, grown)
	}
	step("building, running and measuring Rust")
	return v, nil
}

func (v *verdict) grew(program string, grown []growth) {
	for _, one := range grown {
		if program == helloWorld {
			v.problems = append(v.problems, program+" may never grow: "+one.String())
		} else {
			v.growth = append(v.growth, program+": "+one.String())
		}
	}
}

func (g *gate) buildAllGo(all []program) ([]golang, error) {
	built, failed := make([]golang, len(all)), make([]error, len(all))
	var group sync.WaitGroup
	free := make(chan struct{}, max(1, runtime.NumCPU()/2))
	for i, p := range all {
		group.Go(func() {
			free <- struct{}{}
			defer func() { <-free }()
			built[i], failed[i] = g.buildGo(p)
		})
	}
	group.Wait()
	return built, errors.Join(failed...)
}

func (g *gate) judgeProgram(before, now *translator, p program, inGo *golang, failedBefore, failedNow error, limit int) (r row, problem string, grown []growth, err error) {
	r = row{name: p.name, behavior: "right"}
	wrong, err := g.wrong(now, p, inGo, failedNow)
	if err != nil {
		return r, "", nil, err
	}
	if inGo.varies {
		r.behavior = "varies"
		if inGo.finishes {
			r.behavior = "varies, finishes like Go"
		}
	}
	if failedBefore == nil && failedNow == nil {
		if r.before, err = g.sizeOf(before, p); err != nil {
			return r, "", nil, err
		}
		if r.now, err = g.sizeOf(now, p); err != nil {
			return r, "", nil, err
		}
		r.measured = true
		grown = r.now.growthFrom(r.before, limit)
	} else if failedNow == nil {
		if r.now, err = g.sizeOf(now, p); err != nil {
			return r, "", nil, err
		}
		r.before = r.now
		r.before.libraryLines = limit
		grown = r.now.growthFrom(r.before, limit)
	}
	if wrong == "" {
		return r, "", grown, nil
	}
	r.complaint = wrong
	wrongBefore, err := g.wrong(before, p, inGo, failedBefore)
	if err != nil {
		return r, "", nil, err
	}
	if wrongBefore == "" {
		r.behavior = "wrong"
		return r, "it was right and is wrong now: " + wrong, grown, nil
	}
	r.behavior = "wrong, as before"
	return r, "", grown, nil
}

func (g *gate) wrong(t *translator, p program, inGo *golang, failed error) (string, error) {
	if failed != nil {
		return failed.Error(), nil
	}
	built, err := g.compile(t, p)
	var doesNotCompile *rejected
	if errors.As(err, &doesNotCompile) {
		return err.Error(), nil
	}
	if err != nil {
		return "", err
	}
	defer os.Remove(built)
	return inGo.wrong(built)
}

func (g *gate) sizeOf(t *translator, p program) (size, error) {
	own, err := t.ownPackages(p)
	if err != nil {
		return size{}, err
	}
	s, err := g.measure(t, p, own)
	if err != nil {
		return s, err
	}
	if _, err := run(command{dir: t.output(p), name: "cargo", args: []string{"generate-lockfile", "--quiet"}}); err != nil {
		return s, err
	}
	locked, err := os.ReadFile(filepath.Join(t.output(p), "Cargo.lock"))
	for _, one := range packageFromOutside.FindAllSubmatch(locked, -1) {
		s.outside = append(s.outside, string(one[1]))
	}
	return s, err
}

var packageFromOutside = regexp.MustCompile(`(?m)^name = "(.+)"\nversion = .+\nsource = `)

func judgeFile(file string) bool {
	return strings.HasPrefix(file, "tools/gate/") || file == ".github/workflows/gate.yml" || file == ".github/workflows/approve.yml" || file == ".devcli.toml" || file == "tools/land"
}

func scope(files []string) (string, error) {
	judge, other, docs := false, false, true
	for _, file := range files {
		if judgeFile(file) {
			judge = true
		} else {
			other = true
		}
		if file != "AGENTS.md" && file != "README.md" && file != "ROADMAP.md" && !(strings.HasPrefix(file, "docs/") && strings.HasSuffix(file, ".md")) {
			docs = false
		}
	}
	switch {
	case judge && other:
		return "", errors.New("land changes to the gate separately from all other changes")
	case judge:
		return "judge", nil
	case docs && other:
		return "docs", nil
	default:
		return "code", nil
	}
}

func (g *gate) changes(revisions ...string) ([]string, error) {
	args := append([]string{"log", "--format=", "--name-only", "-z", "--no-renames", "--diff-merges=first-parent"}, revisions...)
	raw, err := run(command{dir: g.repo, name: "git", args: append(args, "--")})
	if err != nil {
		return nil, err
	}
	return strings.Split(strings.TrimSuffix(string(raw), "\x00"), "\x00"), nil
}

func (g *gate) plan(against, commit string) (string, error) {
	files, err := g.changes(against + ".." + commit)
	if err != nil {
		return "", err
	}
	kind, err := scope(files)
	if err != nil || kind != "judge" {
		return kind, err
	}
	for _, file := range files {
		rel, ok := strings.CutPrefix(file, everydayPrograms+"/")
		if !ok {
			continue
		}
		group, rest, _ := strings.Cut(rel, "/")
		name, path, ok := strings.Cut(rest, "/")
		if !ok {
			continue
		}
		target := everydayPrograms + "/" + group + "/" + name
		if strings.HasPrefix(path, handWritten+"/") {
			target = file
		}
		was, err := g.git("--literal-pathspecs", "ls-tree", against, "--", target)
		if err != nil {
			return "", err
		}
		if was != "" {
			return "", fmt.Errorf("a change to the gate changes an existing program: %s", file)
		}
	}
	at := func(rev, file string) ([]byte, error) {
		return run(command{dir: g.repo, name: "git", args: []string{"show", rev + ":" + file}})
	}
	old, err := at(against, "tools/gate/verdicts.tsv")
	if err != nil {
		return "", err
	}
	proposed, err := at(commit, "tools/gate/verdicts.tsv")
	if err != nil {
		return "", err
	}
	if len(old) == 0 || !bytes.HasPrefix(proposed, old) {
		return "", errors.New("the list of known verdicts may only grow")
	}
	if old, err = at(against, libraryLimits); err != nil {
		return "", err
	}
	if proposed, err = at(commit, libraryLimits); err != nil {
		return "", err
	}
	was, err := limitsIn(string(old))
	if err != nil {
		return "", err
	}
	is, err := limitsIn(string(proposed))
	if err != nil {
		return "", err
	}
	for program, allowed := range was {
		if limit, listed := is[program]; !listed || limit > allowed {
			return "", fmt.Errorf("the limit on %s's library may only go down, from %d", program, allowed)
		}
	}
	return kind, nil
}

func (g *gate) mixedCommits(against, commit string) ([]string, error) {
	commits, err := g.git("rev-list", against+".."+commit)
	if err != nil {
		return nil, err
	}
	var problems []string
	for _, one := range strings.Fields(commits) {
		files, err := g.changes("-1", one)
		if err != nil {
			return nil, err
		}
		if _, err := scope(files); err != nil {
			problems = append(problems, one+": "+err.Error())
		}
	}
	return problems, nil
}

func (v verdict) table() string {
	var t strings.Builder
	fmt.Fprintf(&t, "%s against %s\n\n", v.commit, v.against)
	t.WriteString("| program | behavior | tokens | lines | names not in its Go | comments not in its Go | library lines | packages from outside |\n| --- | --- | --- | --- | --- | --- | --- | --- |\n")
	for _, r := range v.rows {
		if !r.measured {
			fmt.Fprintf(&t, "| %s | %s | | | | | | |\n", r.name, r.behavior)
			continue
		}
		fmt.Fprintf(&t, "| %s | %s |", r.name, r.behavior)
		for _, n := range [][2]int{
			{r.before.tokens, r.now.tokens}, {r.before.lines, r.now.lines}, {len(r.before.names), len(r.now.names)},
			{len(r.before.comments), len(r.now.comments)}, {r.before.libraryLines, r.now.libraryLines}, {len(r.before.outside), len(r.now.outside)},
		} {
			if n[0] == n[1] {
				fmt.Fprintf(&t, " %d |", n[1])
			} else {
				fmt.Fprintf(&t, " %d, was %d |", n[1], n[0])
			}
		}
		t.WriteString("\n")
	}
	for _, r := range v.rows {
		if r.complaint != "" {
			fmt.Fprintf(&t, "\n%s: %s\n", r.name, r.complaint)
		}
	}
	if len(v.growth) > 0 {
		fmt.Fprintf(&t, "\nThis growth needs a yes from someone who did not write the change:\n\n- %s\n", strings.Join(v.growth, "\n- "))
	}
	fmt.Fprintf(&t, "\n%s\n", strings.Join(v.took, ", "))
	return t.String()
}

func (g *gate) checkVerdicts(list string) error {
	text, err := os.ReadFile(filepath.Join(g.repo, list))
	if err != nil {
		return err
	}
	var wrong []string
	for line := range strings.Lines(string(text)) {
		fields := strings.Split(strings.TrimRight(line, "\n"), "\t")
		if len(fields) != 4 {
			return fmt.Errorf("%s: %q isn't a commit, a verdict, programs and a reason", list, line)
		}
		commit, want, programs := fields[0], fields[1], fields[2]
		before, now, between := strings.Cut(commit, "..")
		if !between {
			before, now = commit+"^", commit
		}
		v, err := g.judge(now, before, selection{only: programs, shard: "0/1"}, nil)
		if err != nil {
			return fmt.Errorf("%s: %w", commit, err)
		}
		fmt.Print(v.table())
		for _, r := range v.rows {
			if !r.measured {
				wrong = append(wrong, fmt.Sprintf("%s: %s could not be measured", commit, r.name))
			}
		}
		got := "accept"
		if v.refusal() != nil || len(v.growth) > 0 {
			got = "refuse"
		}
		if got != want {
			wrong = append(wrong, fmt.Sprintf("%s: %s, and it must %s", commit, got, want))
		}
	}
	if len(wrong) > 0 {
		return errors.New(strings.Join(wrong, "\n"))
	}
	return nil
}
