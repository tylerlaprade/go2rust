package main

import (
	"bytes"
	"errors"
	"fmt"
	"io/fs"
	"maps"
	"path/filepath"
	"slices"
	"strings"
)

func (t *translator) differsFromHandWritten(p program) (string, error) {
	wanted, err := files(filepath.Join(p.source(), handWritten))
	if errors.Is(err, fs.ErrNotExist) || p.name == inventory {
		return "it has no hand-written Rust", nil
	}
	if err != nil {
		return "", err
	}
	got, err := files(t.output(p))
	if err != nil {
		return "", err
	}
	maps.DeleteFunc(got, func(name string, _ []byte) bool { return name == "Cargo.lock" || name == ".go2rust-sources" })
	for _, name := range slices.Sorted(maps.Keys(wanted)) {
		if text, ok := got[name]; !ok {
			return "it has no " + name, nil
		} else if !bytes.Equal(text, wanted[name]) {
			return name + " is not the hand-written one", nil
		}
		delete(got, name)
	}
	if len(got) > 0 {
		return "it also has " + strings.Join(slices.Sorted(maps.Keys(got)), ", "), nil
	}
	return "", nil
}

func strayed(before, now *translator, p program) ([]string, error) {
	was, err := before.differsFromHandWritten(p)
	if err != nil || was != "" {
		return nil, err
	}
	is, err := now.differsFromHandWritten(p)
	if err != nil || is == "" {
		return nil, err
	}
	return []string{fmt.Sprintf("it was the hand-written Rust and no longer is: %s", is)}, nil
}
