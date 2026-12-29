package main

import (
	"bytes"
	"errors"
	"fmt"
	"maps"
	"os"
	"path/filepath"
	"regexp"
	"runtime"
	"strconv"
	"strings"
	"sync"
	"time"
)

type verdict struct {
	commit, against string
	rows            []row
	problems        []string
	took            []string
	uncounted       string
}

type row struct {
	name        string
	behavior    string
	complaint   string
	before, now size
	measured    bool
}

type side struct {
	compiled compiled
	size     size
	broken   error
}

func (v verdict) refusal() error {
	if len(v.problems) == 0 {
		return nil
	}
	return errors.New("refused:\n" + strings.Join(v.problems, "\n"))
}

func (g *gate) judge(commit, against string, chosen selection) (verdict, error) {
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
	failedBefore, failedNow := g.translateAll(all, before.translate), g.translateAll(all, now.translate)
	step("translating")
	if v.uncounted, err = g.countWhatIsUsed(before, now, all, failedBefore, failedNow); err != nil {
		return v, err
	}
	step("translating with their own libraries")
	inGo, err := g.buildAllGo(all)
	if err != nil {
		return v, err
	}
	step("building and running Go")
	for i, p := range all {
		r, problems, err := g.judgeProgram(before, now, p, &inGo[i], failedBefore[p.name], failedNow[p.name])
		if err != nil {
			return v, fmt.Errorf("%s: %w", p.name, err)
		}
		if failedBefore[p.name] == nil && failedNow[p.name] == nil {
			left, err := strayed(before, now, p)
			if err != nil {
				return v, fmt.Errorf("%s: %w", p.name, err)
			}
			problems = append(problems, left...)
		}
		v.rows = append(v.rows, r)
		if r.before.standalone != nil && r.now.standalone != nil {
			v.rows = append(v.rows, row{name: p.name + " (standalone)", behavior: "counted", measured: true, before: *r.before.standalone, now: *r.now.standalone})
		}
		for _, problem := range problems {
			v.problems = append(v.problems, p.name+": "+problem)
		}
	}
	step("building, running and measuring Rust")
	return v, nil
}

func (g *gate) countWhatIsUsed(before, now *translator, all []program, failedBefore, failedNow map[string]error) (string, error) {
	if !before.writesOwnLibraries() {
		return "", nil
	}
	previous := g.translateAll(all, before.translateWithItsLibrary)
	var rejected []string
	for _, p := range all {
		if failedBefore[p.name] != nil {
			continue
		}
		if previous[p.name] != nil {
			rejected = append(rejected, p.name)
			continue
		}
		crates, _, err := before.library(p)
		if err != nil {
			return "", err
		}
		if crates == 0 {
			continue
		}
		used, err := before.leavesOutWhatIsUnused(p)
		if err != nil {
			return "", err
		}
		if used {
			if now.explainedLines, err = g.explainedLines(before.commit, now.commit); err != nil {
				return "", err
			}
			before.countsWhatIsUsed, now.countsWhatIsUsed = true, true
		}
		break
	}
	if len(previous) == len(all) && len(rejected) != 0 {
		return fmt.Sprintf("library lines weren't counted: %s can't write %s with a library of its own", before.commit, strings.Join(rejected, ", ")), nil
	}
	before.standalone, now.standalone = true, true
	maps.Copy(failedBefore, previous)
	maps.Copy(failedNow, g.translateAll(all, now.translateWithItsLibrary))
	return "", nil
}

const libraryLinesNamed = "Adds-library-lines"

var libraryLinesExplained = regexp.MustCompile(`(?m)^` + libraryLinesNamed + `: (\d+), #\d+$`)

func (g *gate) explainedLines(against, commit string) (int, error) {
	messages, err := g.git("log", "--format=%B", against+".."+commit)
	if err != nil {
		return 0, err
	}
	return explainedIn(messages)
}

func explainedIn(messages string) (int, error) {
	total := 0
	for _, explained := range libraryLinesExplained.FindAllStringSubmatch(messages, -1) {
		n, err := strconv.Atoi(explained[1])
		if err != nil {
			return 0, err
		}
		total += n
	}
	return total, nil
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

func (g *gate) build(t *translator, p program, profile string, failed error) (side, error) {
	if failed != nil {
		return side{broken: failed}, nil
	}
	c, err := g.compile(t, p, profile)
	var doesNotCompile *rejected
	if errors.As(err, &doesNotCompile) {
		return side{broken: err}, nil
	}
	if err != nil {
		return side{}, err
	}
	s, err := g.measure(t, p, c)
	return side{compiled: c, size: s}, err
}

func (g *gate) judgeProgram(before, now *translator, p program, inGo *golang, failedBefore, failedNow error) (row, []string, error) {
	r := row{name: p.name}
	is, err := g.build(now, p, "dev", failedNow)
	if err != nil {
		return r, nil, err
	}
	defer func() {
		if is.compiled.program != "" {
			os.Remove(is.compiled.program)
		}
	}()
	wrong := ""
	if is.broken != nil {
		wrong = is.broken.Error()
	} else if wrong, err = inGo.wrong(is.compiled.program); err != nil {
		return r, nil, err
	}
	r.behavior = map[bool]string{true: "varies", false: "right"}[inGo.varies]
	if inGo.varies && inGo.finishes {
		r.behavior = "varies, finishes like Go"
	}
	if wrong != "" {
		r.behavior, r.complaint = "wrong", wrong
	}
	was, err := g.build(before, p, "check", failedBefore)
	if err != nil {
		return r, nil, err
	}
	var grown []growth
	if is.broken == nil && was.broken == nil {
		r.before, r.now, r.measured = was.size, is.size, true
		grown = is.size.growthFrom(was.size)
	}
	if wrong == "" && len(grown) == 0 {
		return r, nil, nil
	}
	rightBefore, err := g.wasRight(before, p, inGo, was)
	if err != nil {
		return r, nil, err
	}
	switch {
	case wrong != "" && rightBefore:
		return r, []string{"it was right and is wrong now: " + wrong}, nil
	case wrong != "":
		r.behavior = "wrong, as before"
	case !rightBefore:
		r.behavior += ", was wrong"
		return r, nil, nil
	}
	var problems []string
	for _, g := range grown {
		problems = append(problems, g.String())
	}
	return r, problems, nil
}

func (g *gate) wasRight(before *translator, p program, inGo *golang, was side) (bool, error) {
	if was.broken != nil {
		return false, nil
	}
	built, err := g.compile(before, p, "dev")
	if err != nil {
		return false, err
	}
	defer os.Remove(built.program)
	wrong, err := inGo.wrong(built.program)
	return wrong == "", err
}

func judgeFile(file string) bool {
	return strings.HasPrefix(file, "tools/gate/") || file == ".github/workflows/gate.yml" || file == ".devcli.toml" || file == "tools/land"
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
	list := func(rev string) ([]byte, error) {
		return run(command{dir: g.repo, name: "git", args: []string{"show", rev + ":tools/gate/verdicts.tsv"}})
	}
	old, err := list(against)
	if err != nil {
		return "", err
	}
	proposed, err := list(commit)
	if err != nil {
		return "", err
	}
	if len(old) == 0 || !bytes.HasPrefix(proposed, old) {
		return "", errors.New("the list of known verdicts may only grow")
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
	t.WriteString("| program | behavior | tokens | tokens from library macros | bytes of literals | lines | names not in its Go | comments not in its Go | Cargo.toml lines | crates | library lines | TOML bytes | other bytes | metadata bytes | vendor bytes |\n| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |\n")
	for _, r := range v.rows {
		if !r.measured {
			fmt.Fprintf(&t, "| %s | %s | | | | | | | | | | | | | |\n", r.name, r.behavior)
			continue
		}
		fmt.Fprintf(&t, "| %s | %s |", r.name, r.behavior)
		for _, n := range [][2]int{
			{r.before.tokens, r.now.tokens}, {r.before.fromMacros, r.now.fromMacros}, {r.before.literals, r.now.literals}, {r.before.lines, r.now.lines}, {len(r.before.names), len(r.now.names)}, {len(r.before.comments), len(r.now.comments)},
			{r.before.manifestLines, r.now.manifestLines}, {r.before.crates, r.now.crates}, {r.before.libraryLines, r.now.libraryLines},
			{r.before.toml, r.now.toml}, {r.before.data, r.now.data}, {r.before.metadata, r.now.metadata}, {r.before.vendorBytes, r.now.vendorBytes},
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
	if v.uncounted != "" {
		fmt.Fprintf(&t, "\n%s\n", v.uncounted)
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
		v, err := g.judge(commit, commit+"^", selection{only: programs, shard: "0/1"})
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
		if v.refusal() != nil {
			got = "refuse"
			fmt.Println(v.refusal())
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
