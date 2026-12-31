package main

import (
	"errors"
	"fmt"
	"io/fs"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"slices"
	"strconv"
	"strings"
	"sync"

	"golang.org/x/mod/modfile"
)

func fixtures(root string) ([]program, error) {
	var all []program
	for _, pattern := range []string{"tests/*/main.go", "tests/XFAIL/*/main.go"} {
		sources, err := filepath.Glob(filepath.Join(root, filepath.FromSlash(pattern)))
		if err != nil {
			return nil, err
		}
		for _, source := range sources {
			dir := filepath.Dir(source)
			if _, err := os.Stat(filepath.Join(dir, "expected_output.txt")); errors.Is(err, fs.ErrNotExist) {
				continue
			} else if err != nil {
				return nil, err
			}
			name, err := filepath.Rel(filepath.Join(root, "tests"), dir)
			if err != nil {
				return nil, err
			}
			all = append(all, program{name: filepath.ToSlash(name), module: dir, inModule: "."})
		}
	}
	return all, nil
}

type written struct {
	tokens, lines int
	usesLibrary   bool
	failed        error
}

func (g *gate) judgeFixtures(commit, against string, chosen selection) (string, []string, error) {
	before, err := g.translatorAt(against, "before")
	if err != nil {
		return "", nil, err
	}
	now, err := g.translatorAt(commit, "now")
	if err != nil {
		return "", nil, err
	}
	all, err := fixtures(before.source)
	if err != nil {
		return "", nil, err
	}
	if all, err = chosen.of(all); err != nil {
		return "", nil, err
	}
	if err := g.buildTruth(); err != nil {
		return "", nil, err
	}
	was, err := g.writtenFor(before, all)
	if err != nil {
		return "", nil, err
	}
	is, err := g.writtenFor(now, all)
	if err != nil {
		return "", nil, err
	}
	problems, err := g.fixtureRegressions(before, all, was, is)
	return fixtureTable(all, was, is), problems, err
}

func (g *gate) buildTruth() error {
	g.truth = filepath.Join(g.work, executable("go-truth"))
	_, err := run(command{dir: g.source, name: "go", args: []string{"build", "-o", g.truth, "./tools/go-truth"}})
	return err
}

func (g *gate) runFixture(t *translator, p program) (wrong, failure error) {
	built, err := g.compile(t, p, "dev")
	if err != nil {
		if _, rejected := errors.AsType[*rejected](err); rejected {
			return err, nil
		}
		return nil, err
	}
	defer os.Remove(built.program)
	out, err := run(command{dir: g.source, name: g.truth, args: []string{"-program", built.program, "-profile", "dev", "-timeout", "30s", p.source()}})
	if exit, ok := errors.AsType[*exec.ExitError](err); ok {
		switch exit.ExitCode() {
		case 3:
			return fmt.Errorf("%w: %s", err, out), nil
		case 4:
			return nil, nil
		}
	}
	return nil, err
}

func (g *gate) fixtureRegressions(before *translator, all []program, was, is []written) ([]string, error) {
	var problems []string
	for i, p := range all {
		if was[i].failed != nil || was[i].usesLibrary || !is[i].usesLibrary {
			continue
		}
		if err := before.translate(p); err != nil {
			return nil, err
		}
		wrong, err := g.runFixture(before, p)
		if err != nil {
			return nil, err
		}
		if wrong == nil {
			problems = append(problems, p.name+": it was right without a library and uses one now")
		}
	}
	return problems, nil
}

func (g *gate) writtenFor(t *translator, all []program) ([]written, error) {
	sizes, failed := make([]written, len(all)), make([]error, len(all))
	var group sync.WaitGroup
	free := make(chan struct{}, g.jobs)
	turns := map[string]*sync.Mutex{}
	for i, p := range all {
		module, err := p.modulePath()
		if err != nil {
			return nil, err
		}
		if turns[module] == nil {
			turns[module] = new(sync.Mutex)
		}
		turn := turns[module]
		group.Go(func() {
			turn.Lock()
			defer turn.Unlock()
			free <- struct{}{}
			defer func() { <-free }()
			if err := t.translate(p); err != nil {
				sizes[i].failed = err
				return
			}
			own, err := t.ownPackages(p)
			if err != nil {
				failed[i] = err
				return
			}
			sizes[i], failed[i] = g.written(t, p, own)
			for _, measured := range append(own, t.output(p)) {
				failed[i] = errors.Join(failed[i], os.RemoveAll(measured))
			}
		})
	}
	group.Wait()
	return sizes, errors.Join(failed...)
}

func (p program) modulePath() (string, error) {
	text, err := os.ReadFile(filepath.Join(p.module, "go.mod"))
	if errors.Is(err, fs.ErrNotExist) {
		return p.module, nil
	}
	return modfile.ModulePath(text), err
}

func (g *gate) written(t *translator, p program, own []string) (written, error) {
	var w written
	out := t.output(p)
	var sources []string
	for _, dir := range append(own, out) {
		err := filepath.WalkDir(dir, func(path string, entry fs.DirEntry, err error) error {
			if err != nil || entry.IsDir() || dir == out && t.isTheTranslatorsOwn(path) {
				return err
			}
			text, err := os.ReadFile(path)
			if filepath.Base(path) == "Cargo.toml" {
				w.usesLibrary = w.usesLibrary || namesALibrary.Match(text)
			}
			if filepath.Ext(path) != ".rs" {
				return err
			}
			w.lines += lines(text)
			sources = append(sources, path)
			return err
		})
		if err != nil {
			return w, err
		}
	}
	counted, err := run(command{name: g.counter, args: sources})
	if err != nil {
		return w, err
	}
	for line := range strings.Lines(string(counted)) {
		value, ok := strings.CutPrefix(strings.TrimRight(line, "\n"), "tokens\t")
		if !ok {
			continue
		}
		n, err := strconv.Atoi(value)
		if err != nil {
			return w, err
		}
		w.tokens += n
	}
	return w, nil
}

var namesALibrary = regexp.MustCompile(`(?m)^\[(.*\.)?(build-)?dependencies(\.[^]]+)?\]\n+[^\[\s]`)

func fixtureTable(all []program, was, is []written) string {
	var b strings.Builder
	var before, now written
	var changed []int
	for i, p := range all {
		switch {
		case is[i].failed != nil && was[i].failed == nil:
			fmt.Fprintf(&b, "%s was translated and no longer is: %s\n\n", p.name, is[i].failed)
		case is[i].failed != nil:
			fmt.Fprintf(&b, "%s isn't translated by either\n\n", p.name)
		case was[i].failed != nil:
			fmt.Fprintf(&b, "%s is translated now: %d tokens, %d lines\n\n", p.name, is[i].tokens, is[i].lines)
		default:
			before.tokens, before.lines = before.tokens+was[i].tokens, before.lines+was[i].lines
			now.tokens, now.lines = now.tokens+is[i].tokens, now.lines+is[i].lines
			if was[i].tokens != is[i].tokens || was[i].lines != is[i].lines || was[i].usesLibrary != is[i].usesLibrary {
				changed = append(changed, i)
			}
		}
	}
	slices.SortStableFunc(changed, func(a, c int) int { return (is[c].tokens - was[c].tokens) - (is[a].tokens - was[a].tokens) })
	b.WriteString("| fixture | tokens | lines |\n| --- | --- | --- |\n")
	fmt.Fprintf(&b, "| all of them | %d, was %d | %d, was %d |\n", now.tokens, before.tokens, now.lines, before.lines)
	for _, i := range changed {
		fmt.Fprintf(&b, "| %s | %d, was %d | %d, was %d |\n", all[i].name, is[i].tokens, was[i].tokens, is[i].lines, was[i].lines)
	}
	return b.String()
}
