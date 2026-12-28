package main

import (
	"errors"
	"io/fs"
	"os"
	"path/filepath"
	"regexp"
	"slices"
)

var crateAt = regexp.MustCompile(`\bpath = "([^"]+)"`)

func (o *outputTree) leaveOutUnused(started map[string]string) error {
	vendor := filepath.Join(o.top, "vendor")
	crates, err := cratesBelow(o.top)
	if err != nil {
		return err
	}
	used := map[string]bool{}
	var use func(dir string) error
	use = func(dir string) error {
		if !crates[dir] || used[dir] {
			return nil
		}
		used[dir] = true
		manifest, err := os.ReadFile(filepath.Join(dir, "Cargo.toml"))
		if err != nil {
			return err
		}
		for _, at := range crateAt.FindAllSubmatch(manifest, -1) {
			if err := use(filepath.Join(dir, filepath.FromSlash(string(at[1])))); err != nil {
				return err
			}
		}
		return nil
	}
	for dir := range crates {
		if !isBelow(dir, vendor) || isBelow(dir, o.testsFolder()) {
			if err := use(dir); err != nil {
				return err
			}
		}
	}
	if err := use(o.runtime()); err != nil {
		return err
	}
	for _, pkgPath := range sortedPaths(started) {
		if err := use(o.dirs[pkgPath]); err != nil {
			return err
		}
	}
	return removeCrates(vendor, o.runtime(), crates, used)
}

func cratesBelow(top string) (map[string]bool, error) {
	crates := map[string]bool{}
	return crates, filepath.WalkDir(top, func(path string, entry fs.DirEntry, err error) error {
		if err == nil && entry.Name() == "Cargo.toml" {
			crates[filepath.Dir(path)] = true
		}
		return err
	})
}

func isBelow(path, dir string) bool {
	below, err := filepath.Rel(dir, path)
	return err == nil && filepath.IsLocal(below)
}

func removeCrates(vendor, runtime string, crates, used map[string]bool) error {
	var folders []string
	err := filepath.WalkDir(vendor, func(path string, entry fs.DirEntry, err error) error {
		switch {
		case err != nil:
			return err
		case path == runtime:
			return filepath.SkipDir
		case entry.IsDir():
			folders = append(folders, path)
			return nil
		}
		crate := filepath.Dir(path)
		for !crates[crate] && crate != vendor {
			crate = filepath.Dir(crate)
		}
		if crates[crate] && !used[crate] {
			return os.Remove(path)
		}
		return nil
	})
	if errors.Is(err, fs.ErrNotExist) {
		return nil
	}
	if err != nil {
		return err
	}
	for _, folder := range slices.Backward(folders) {
		held, err := os.ReadDir(folder)
		if err != nil {
			return err
		}
		if len(held) == 0 {
			if err := os.Remove(folder); err != nil {
				return err
			}
		}
	}
	return nil
}
