package main

import (
	"errors"
	"fmt"
	"io/fs"
	"os"
	"path/filepath"
	"regexp"
	"runtime"
	"strings"
	"sync"
)

type translator struct {
	commit, source, binary, cache, runtime, outputs, target string
	golang                                                  []string
	besideTheGo, countsWhatIsUsed                           bool
	explainedLines                                          int
}

func (g *gate) translatorAt(commit, name string) (*translator, error) {
	base := filepath.Join(g.work, name)
	t := &translator{
		commit: commit,
		source: filepath.Join(base, "source"), binary: filepath.Join(base, executable("go2rust")),
		cache: filepath.Join(base, "cache"), outputs: filepath.Join(base, "programs"), target: filepath.Join(base, "target"),
	}
	err := g.extract(commit, t.source)
	if err != nil {
		return nil, err
	}
	for _, stale := range []string{t.cache, t.outputs, t.whole()} {
		if err := os.RemoveAll(stale); err != nil {
			return nil, err
		}
	}
	if t.golang, err = goRelease(t.source); err != nil {
		return nil, err
	}
	for _, main := range []struct {
		dir, runtime string
		besideTheGo  bool
	}{{"cmd/go2rust", filepath.Join(t.cache, "gort"), false}, {"cmd/go2rust-rules", filepath.Join(t.source, "rt"), false}, {"go", "", true}} {
		if _, err := os.Stat(filepath.Join(t.source, filepath.FromSlash(main.dir), "main.go")); errors.Is(err, fs.ErrNotExist) {
			continue
		} else if err != nil {
			return nil, err
		}
		t.runtime, t.besideTheGo = main.runtime, main.besideTheGo
		_, err := run(command{dir: t.source, env: t.golang, name: "go", args: []string{"build", "-o", t.binary, "./" + main.dir}})
		return t, err
	}
	return nil, fmt.Errorf("%s has no translator that this knows how to build", commit)
}

var goLine = regexp.MustCompile(`(?m)^go (\d+\.\d+)`)

func goRelease(source string) ([]string, error) {
	text, err := os.ReadFile(filepath.Join(source, "go.mod"))
	if err != nil {
		return nil, err
	}
	asked := goLine.FindSubmatch(text)
	if asked == nil {
		return nil, errors.New("its go.mod names no Go release")
	}
	if strings.HasPrefix(runtime.Version(), "go"+string(asked[1])) {
		return nil, nil
	}
	return []string{"GOTOOLCHAIN=go" + string(asked[1]) + ".0"}, nil
}

func (t *translator) output(p program) string { return filepath.Join(t.outputs, p.name) }

func (t *translator) translate(p program) error {
	out := t.output(p)
	if !t.besideTheGo {
		args := []string{"-cache", t.cache}
		if !strings.HasPrefix(t.runtime, t.cache) {
			args = append(args, "-runtime", t.runtime)
		}
		_, err := run(command{dir: p.module, env: t.golang, name: t.binary, args: append(args, p.argument(), out)})
		return err
	}
	if err := copyGo(filepath.Join(p.module, p.inModule), out); err != nil {
		return err
	}
	_, err := run(command{name: t.binary, args: []string{out}})
	return err
}

func copyGo(from, to string) error {
	return filepath.WalkDir(from, func(path string, entry fs.DirEntry, err error) error {
		if err != nil || entry.IsDir() || filepath.Ext(path) != ".go" {
			return err
		}
		inside, err := filepath.Rel(from, path)
		if err != nil {
			return err
		}
		text, err := os.ReadFile(path)
		if err != nil {
			return err
		}
		copied := filepath.Join(to, inside)
		return errors.Join(os.MkdirAll(filepath.Dir(copied), 0o755), os.WriteFile(copied, text, 0o644))
	})
}

func (t *translator) whole() string { return t.outputs + "-whole" }

func (t *translator) translateWithItsLibrary(p program) error {
	_, err := run(command{dir: p.module, env: t.golang, name: t.binary, args: []string{p.argument(), filepath.Join(t.whole(), p.name)}})
	return err
}

func (t *translator) linesOfItsOwnLibrary(p program) (int, error) {
	vendor := filepath.Join(t.whole(), p.name, "vendor")
	total := 0
	err := filepath.WalkDir(vendor, func(path string, entry fs.DirEntry, err error) error {
		if err != nil || entry.IsDir() || filepath.Ext(path) != ".rs" {
			return err
		}
		text, err := os.ReadFile(path)
		total += lines(text)
		return err
	})
	if errors.Is(err, fs.ErrNotExist) {
		return 0, nil
	}
	return total, err
}

func (t *translator) writesOwnLibraries() bool {
	return !t.besideTheGo && strings.HasPrefix(t.runtime, t.cache)
}

func (t *translator) leavesOutWhatIsUnused(p program) (bool, error) {
	used, err := t.linesOfItsOwnLibrary(p)
	if err != nil {
		return false, err
	}
	_, shared, err := t.library(p)
	return used < shared, err
}

func (g *gate) translateAll(all []program, translate func(program) error) map[string]error {
	failed := map[string]error{}
	var mutex sync.Mutex
	var group sync.WaitGroup
	free := make(chan struct{}, g.jobs)
	for _, p := range all {
		group.Go(func() {
			free <- struct{}{}
			defer func() { <-free }()
			if err := translate(p); err != nil {
				mutex.Lock()
				defer mutex.Unlock()
				failed[p.name] = err
			}
		})
	}
	group.Wait()
	return failed
}

func (t *translator) isTheTranslatorsOwn(path string) bool {
	return strings.HasPrefix(path, t.cache+string(filepath.Separator)) || t.runtime != "" && strings.HasPrefix(path, t.runtime+string(filepath.Separator)) || strings.Contains(path, string(filepath.Separator)+"vendor"+string(filepath.Separator))
}
