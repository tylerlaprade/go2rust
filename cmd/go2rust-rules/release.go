package main

import (
	"fmt"
	"os/exec"
	"strings"
)

const goRelease = "go1.27"

func checkRelease(srcDir string) (string, error) {
	cmd := exec.Command("go", "env", "GOVERSION")
	cmd.Dir = srcDir
	out, err := cmd.Output()
	if err != nil {
		return "", fmt.Errorf("go env GOVERSION: %w", err)
	}
	release := strings.TrimSpace(string(out))
	return release, matchRelease(release)
}

func matchRelease(installed string) error {
	if installed == goRelease || strings.HasPrefix(installed, goRelease+".") {
		return nil
	}
	return fmt.Errorf("the runtime needs %s, and the go command here is %s; put %s first in PATH, or set GOTOOLCHAIN to one of its releases", goRelease, installed, goRelease)
}
