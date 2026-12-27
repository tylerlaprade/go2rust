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
	cmd := exec.Command("go", "env", "GOVERSION", "GOROOT", "GOEXPERIMENT")
	cmd.Dir = srcDir
	out, err := cmd.Output()
	if err != nil {
		return fmt.Errorf("go env GOVERSION GOROOT GOEXPERIMENT: %w", err)
	}
	settings := strings.Split(strings.ReplaceAll(string(out), "\r\n", "\n"), "\n")
	if len(settings) < 3 {
		return fmt.Errorf("go env GOVERSION GOROOT GOEXPERIMENT printed %q", out)
	}
	version, root, experiments := settings[0], settings[1], settings[2]
	if err := matchRelease(version); err != nil {
		return err
	}
	if os.Getenv("GOROOT") != "" {
		if err := os.Setenv("GOROOT", root); err != nil {
			return err
		}
	}
	if err := putFirstInPath(filepath.Join(root, "bin")); err != nil {
		return err
	}
	return turnOffSIMD(srcDir, experiments)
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
