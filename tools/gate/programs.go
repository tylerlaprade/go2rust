package main

import (
	"bytes"
	"errors"
	"fmt"
	"io/fs"
	"maps"
	"os"
	"path/filepath"
	"slices"
	"strings"
)

const (
	everydayPrograms = "tools/gate/programs"
	handWritten      = "rust"
	inventory        = "inventory"
)

var inventoryPlaces = []string{"cmd/go2rust/testdata/readable/inventory", "cmd/go2rust-rules/testdata/readable/inventory"}

type program struct {
	name, module, inModule string
}

func (p program) argument() string {
	if p.inModule == "." {
		return "."
	}
	return "./" + p.inModule
}

func (p program) source() string { return filepath.Join(p.module, p.inModule) }

type selection struct {
	only, shard, report string
	sample              bool
}

func (s selection) of(all []program) ([]program, error) {
	if s.only != "" {
		names := strings.Split(s.only, ",")
		chosen := slices.DeleteFunc(slices.Clone(all), func(p program) bool { return !slices.Contains(names, p.name) })
		if len(chosen) != len(names) {
			return nil, fmt.Errorf("not every one of %s is an everyday program", s.only)
		}
		return chosen, nil
	}
	var part, parts int
	if _, err := fmt.Sscanf(s.shard, "%d/%d", &part, &parts); err != nil || part < 0 || part >= parts {
		return nil, fmt.Errorf("%q is not a part of the programs", s.shard)
	}
	var chosen []program
	for i, p := range all {
		if i%parts == part {
			chosen = append(chosen, p)
		}
	}
	return chosen, nil
}

func everyday(root string) ([]program, error) {
	var all []program
	for _, place := range inventoryPlaces {
		if _, err := os.Stat(filepath.Join(root, place)); err == nil {
			all = append(all, program{name: inventory, module: filepath.Join(root, place), inModule: "."})
		}
	}
	groups, err := os.ReadDir(filepath.Join(root, everydayPrograms))
	if errors.Is(err, fs.ErrNotExist) {
		return all, nil
	}
	if err != nil {
		return nil, err
	}
	for _, group := range groups {
		if !group.IsDir() {
			continue
		}
		dir := filepath.Join(root, everydayPrograms, group.Name())
		members, err := os.ReadDir(dir)
		if err != nil {
			return nil, err
		}
		for _, member := range members {
			sources, err := filepath.Glob(filepath.Join(dir, member.Name(), "*.go"))
			if err != nil {
				return nil, err
			}
			if slices.ContainsFunc(sources, func(file string) bool { return !strings.HasSuffix(file, "_test.go") }) {
				p := program{name: group.Name() + "/" + member.Name(), module: dir, inModule: member.Name()}
				if _, err := os.Stat(filepath.Join(p.source(), "go.mod")); err == nil {
					p.module, p.inModule = p.source(), "."
				}
				all = append(all, p)
			}
		}
	}
	return all, nil
}

func everydayOf(judge, earlier, now string) (all []program, problems []string, err error) {
	before, err := everyday(earlier)
	if err != nil {
		return nil, nil, err
	}
	after, err := everyday(now)
	if err != nil {
		return nil, nil, err
	}
	named := map[string]program{}
	for _, p := range after {
		named[p.name] = p
	}
	for _, p := range before {
		kept, ok := named[p.name]
		if !ok {
			problems = append(problems, p.name+": the program is gone")
			continue
		}
		same, err := sameFiles(p.source(), kept.source())
		if err != nil {
			return nil, nil, err
		}
		if !same {
			problems = append(problems, p.name+": its Go or its hand-written Rust changed")
		}
		named[p.name] = p
	}
	own, err := everyday(judge)
	if err != nil {
		return nil, nil, err
	}
	for _, p := range own {
		if _, ok := named[p.name]; !ok {
			named[p.name] = p
		}
	}
	for _, name := range slices.Sorted(maps.Keys(named)) {
		all = append(all, named[name])
	}
	return all, problems, nil
}

func sameFiles(old, kept string) (bool, error) {
	was, err := files(old)
	if err != nil {
		return false, err
	}
	is, err := files(kept)
	if err != nil {
		return false, err
	}
	for name, text := range was {
		if generated(old, name) {
			continue
		}
		if !bytes.Equal(text, is[name]) {
			return false, nil
		}
	}
	for name := range is {
		if _, old := was[name]; !old && !strings.HasPrefix(name, handWritten+"/") {
			return false, nil
		}
	}
	return true, nil
}

func generated(program, name string) bool {
	return filepath.Base(program) == inventory && strings.HasPrefix(name, handWritten+"/")
}

func files(dir string) (map[string][]byte, error) {
	found := map[string][]byte{}
	return found, filepath.WalkDir(dir, func(path string, entry fs.DirEntry, err error) error {
		if err != nil || entry.IsDir() {
			return err
		}
		name, err := filepath.Rel(dir, path)
		if err != nil {
			return err
		}
		found[filepath.ToSlash(name)], err = os.ReadFile(path)
		return err
	})
}
