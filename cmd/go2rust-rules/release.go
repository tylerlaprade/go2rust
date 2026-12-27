package main

import (
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
)

const goRelease = "go1.27"

func useRelease(srcDir string) error {
	cmd := exec.Command("go", "env", "GOVERSION", "GOROOT")
	cmd.Dir = srcDir
	out, err := cmd.Output()
	if err != nil {
		return fmt.Errorf("go env GOVERSION GOROOT: %w", err)
	}
	version, root, _ := strings.Cut(strings.TrimSpace(string(out)), "\n")
	if err := matchRelease(strings.TrimSpace(version)); err != nil {
		return err
	}
	root = strings.TrimSpace(root)
	if os.Getenv("GOROOT") != "" {
		if err := os.Setenv("GOROOT", root); err != nil {
			return err
		}
	}
	return putFirstInPath(filepath.Join(root, "bin"))
}

func putFirstInPath(dir string) error {
	path := os.Getenv("PATH")
	if dirs := filepath.SplitList(path); len(dirs) > 0 && dirs[0] == dir {
		return nil
	}
	return os.Setenv("PATH", dir+string(os.PathListSeparator)+path)
}

func matchRelease(installed string) error {
	if installed == goRelease || strings.HasPrefix(installed, goRelease+".") {
		return nil
	}
	return fmt.Errorf("the runtime needs %s, and the go command here is %s; put %s first in PATH, or set GOTOOLCHAIN to one of its releases", goRelease, installed, goRelease)
}
