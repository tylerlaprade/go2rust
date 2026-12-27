package main

import (
	"bytes"
	"fmt"
	"io/fs"
	"maps"
	"os"
	"path/filepath"
	"slices"
	"strings"
)

const cacheRecord = ".go2rust-"

type tree map[string][]byte

func readTree(dir string) (tree, error) {
	files := tree{}
	err := filepath.WalkDir(dir, func(path string, d fs.DirEntry, err error) error {
		if err != nil || d.IsDir() || strings.HasPrefix(d.Name(), cacheRecord) {
			return err
		}
		rel, err := filepath.Rel(dir, path)
		if err != nil {
			return err
		}
		files[rel], err = os.ReadFile(path)
		return err
	})
	if err != nil {
		return nil, err
	}
	if len(files) == 0 {
		return nil, fmt.Errorf("%s holds no files", dir)
	}
	return files, nil
}

func (t tree) byFolder() map[string]tree {
	folders := map[string]tree{}
	for file, text := range t {
		folder, _, _ := strings.Cut(filepath.ToSlash(file), "/")
		if folders[folder] == nil {
			folders[folder] = tree{}
		}
		folders[folder][file] = text
	}
	return folders
}

func (t tree) crates(names map[string]bool) tree {
	kept := tree{}
	for file, text := range t {
		if names[filepath.Base(filepath.Dir(file))] {
			kept[file] = text
		}
	}
	return kept
}

func (t tree) inFoldersOf(other tree) tree {
	folders := map[string]bool{}
	for file := range other {
		folders[filepath.Dir(file)] = true
	}
	kept := tree{}
	for file, text := range t {
		if folders[filepath.Dir(file)] {
			kept[file] = text
		}
	}
	return kept
}

func differences(kept, fresh tree) []string {
	var found []string
	for _, name := range slices.Sorted(maps.Keys(fresh)) {
		text, ok := kept[name]
		switch {
		case !ok:
			found = append(found, name+" is missing")
		case !bytes.Equal(text, fresh[name]):
			found = append(found, name+" is not what a fresh translation writes: "+firstDifference(text, fresh[name]))
		}
	}
	for _, name := range slices.Sorted(maps.Keys(kept)) {
		if _, ok := fresh[name]; !ok {
			found = append(found, name+" is not in a fresh translation")
		}
	}
	return found
}

func firstDifference(kept, fresh []byte) string {
	keptLines, freshLines := bytes.Split(kept, []byte("\n")), bytes.Split(fresh, []byte("\n"))
	for i := range min(len(keptLines), len(freshLines)) {
		if !bytes.Equal(keptLines[i], freshLines[i]) {
			return fmt.Sprintf("line %d is %.80q, want %.80q", i+1, keptLines[i], freshLines[i])
		}
	}
	return fmt.Sprintf("it has %d lines, want %d", len(keptLines), len(freshLines))
}
