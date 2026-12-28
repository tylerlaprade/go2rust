package main

import (
	"errors"
	"fmt"
	"io/fs"
	"maps"
	"os"
	"path/filepath"
	"slices"
	"strings"
)

var notYetMet = map[string]bool{
	"1hello":  true,
	"2loop":   true,
	"3string": true,
	"5slice":  true,
	"6map":    true,
	"7error":  true,
}

func (r *row) judge(differs string) []string {
	switch {
	case differs == noTarget:
		r.asTarget = "none yet"
		return nil
	case differs == "":
		r.asTarget = "yes"
		if notYetMet[r.name] {
			return []string{r.name + ": its Rust is the hand-written Rust now; take it out of notYetMet in tools/program-size/target.go, so that it stays that way"}
		}
		return nil
	case notYetMet[r.name]:
		r.asTarget = "not yet"
		return nil
	default:
		r.asTarget = "no longer"
		return []string{fmt.Sprintf("%s: its Rust was the hand-written Rust in %s/%s/%s and no longer is: %s", r.name, programs, r.name, target, differs)}
	}
}

const noTarget = "no hand-written Rust"

func (p program) differsFromTarget() (string, error) {
	wanted, err := outputFiles(filepath.Join(p.source, target))
	if errors.Is(err, fs.ErrNotExist) {
		return noTarget, nil
	}
	if err != nil {
		return "", err
	}
	written, err := outputFiles(p.out)
	if err != nil {
		return "", err
	}
	for _, name := range slices.Sorted(maps.Keys(wanted)) {
		if got, ok := written[name]; !ok {
			return "it has no " + name, nil
		} else if got != wanted[name] {
			return name + " is not the hand-written one", nil
		}
	}
	for _, name := range slices.Sorted(maps.Keys(written)) {
		if _, ok := wanted[name]; !ok {
			return "it also has " + name, nil
		}
	}
	return "", nil
}

func outputFiles(dir string) (map[string]string, error) {
	files := map[string]string{}
	return files, filepath.WalkDir(dir, func(path string, entry fs.DirEntry, err error) error {
		if err != nil {
			return err
		}
		name, err := filepath.Rel(dir, path)
		if err != nil || name == "." {
			return err
		}
		if strings.HasPrefix(entry.Name(), ".") || name == "Cargo.lock" {
			if entry.IsDir() {
				return fs.SkipDir
			}
			return nil
		}
		if entry.IsDir() {
			return nil
		}
		text, err := os.ReadFile(path)
		files[filepath.ToSlash(name)] = string(text)
		return err
	})
}
