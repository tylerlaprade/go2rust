package main

import (
	"bytes"
	"crypto/sha256"
	"fmt"
	"io/fs"
	"os"
	"path"
	"path/filepath"
	"slices"
)

const everyVersion = `version = "0.1.0`

func (o *outputTree) versionPackages(translators []*translator) error {
	folders := map[string]bool{o.runtime(): true}
	if o.hasLines() {
		folders[filepath.Join(o.runtime(), "lines")] = true
		folders[filepath.Join(o.runtime(), "positions")] = true
	}
	if !o.tests.none() {
		folders[filepath.Join(o.top, filepath.FromSlash(testRunnerDir))] = true
	}
	for _, t := range translators {
		for dir := range t.crates {
			if o.vendors(dir) {
				folders[dir] = true
			}
		}
	}
	for dir := range plannedKeys(translators) {
		if !o.vendors(dir) {
			continue
		}
		folders[dir] = true
		_, reused := readSourcesIndex(dir)
		for name := range reused {
			if path.Base(name) == "Cargo.toml" {
				folders[filepath.Join(dir, filepath.FromSlash(path.Dir(name)))] = true
			}
		}
	}
	for _, dir := range sortedPaths(folders) {
		if err := versionPackage(dir, folders); err != nil {
			return err
		}
	}
	return nil
}

func versionPackage(dir string, folders map[string]bool) error {
	h := sha256.New()
	err := filepath.WalkDir(dir, func(file string, d fs.DirEntry, err error) error {
		switch {
		case err != nil:
			return err
		case d.IsDir() && file != dir && folders[file]:
			return filepath.SkipDir
		case d.IsDir() || d.Name() == sourcesIndex:
			return nil
		}
		content, err := os.ReadFile(file)
		if err != nil {
			return err
		}
		below, err := filepath.Rel(dir, file)
		if err != nil {
			return err
		}
		fmt.Fprintf(h, "%q %x\n", filepath.ToSlash(below), sha256.Sum256(content))
		return nil
	})
	if err != nil {
		return err
	}
	manifest := filepath.Join(dir, "Cargo.toml")
	text, err := os.ReadFile(manifest)
	if err != nil {
		return err
	}
	at := bytes.Index(text, []byte(everyVersion+`"`))
	if at < 0 {
		return fmt.Errorf("%s has no version to add to", manifest)
	}
	end := at + len(everyVersion)
	return install(manifest, slices.Concat(text[:end], fmt.Appendf(nil, "+%x", h.Sum(nil)[:8]), text[end:]))
}
