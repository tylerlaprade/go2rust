package main

import (
	"errors"
	"fmt"
	"log"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"runtime"
	"strings"

	"go2rust/tools/internal/host"
)

func main() {
	log.SetFlags(0)
	if len(os.Args) != 2 {
		log.Fatal("usage: positions <translated fixture directory>")
	}
	if err := compare(os.Args[1]); err != nil {
		log.Fatal(err)
	}
}

func build(cmd *exec.Cmd) error {
	cmd.Stdout, cmd.Stderr = os.Stdout, os.Stderr
	return cmd.Run()
}

func compare(crate string) error {
	dir, err := os.MkdirTemp("", "positions")
	if err != nil {
		return err
	}
	defer os.RemoveAll(dir)
	reference := filepath.Join(dir, host.Executable("reference"))
	if err := build(exec.Command("go", "build", "-o", reference, "./tools/testdata/positions")); err != nil {
		return err
	}
	want, err := positions(reference, false)
	if err != nil {
		return err
	}
	for _, profile := range []string{"debug", "release"} {
		target := filepath.Join(dir, "target")
		cmd := exec.Command("cargo", "build", "-q", "--manifest-path", filepath.Join(crate, "Cargo.toml"), "--target-dir", target)
		if profile == "release" {
			cmd.Args = append(cmd.Args, "--release")
		}
		cmd.Env = append(os.Environ(), "CARGO_INCREMENTAL=0")
		if report, err := cmd.CombinedOutput(); err != nil {
			return fmt.Errorf("%s build failed: %w\n%s", profile, err, report)
		}
		product := filepath.Join(target, profile, host.Executable(filepath.Base(crate)))
		got, err := positions(product, false)
		if err != nil {
			return err
		}
		if got != want {
			return fmt.Errorf("%s in place: got %q, Go printed %q", profile, got, want)
		}
		fmt.Println(profile, "in place", got)
		exe := filepath.Join(dir, host.Executable(profile))
		if err := os.Rename(product, exe); err != nil {
			return err
		}
		if err := os.RemoveAll(target); err != nil {
			return err
		}
		needsFolder := profile == "debug" && (runtime.GOOS == "darwin" || runtime.GOOS == "windows")
		got, err = positions(exe, needsFolder)
		if err != nil {
			return err
		}
		if !needsFolder && got != want {
			return fmt.Errorf("%s after moving: got %q, Go printed %q", profile, got, want)
		}
		if profile == "release" && runtime.GOOS == "linux" {
			stripped := filepath.Join(dir, "stripped")
			if err := build(exec.Command("strip", "--strip-all", "-o", stripped, exe)); err != nil {
				return err
			}
			trace, err := positions(stripped, false)
			if err != nil {
				return err
			}
			if trace != want {
				return fmt.Errorf("stripped release: got %q, Go printed %q", trace, want)
			}
			fmt.Println("stripped", trace)
		}
		fmt.Println(profile, "after moving", got)
	}
	return nil
}

func positions(exe string, needsFolder bool) (string, error) {
	cmd := exec.Command(exe)
	cmd.Dir = filepath.Dir(exe)
	out, err := cmd.CombinedOutput()
	var status *exec.ExitError
	if !errors.As(err, &status) || status.ExitCode() != 2 {
		return "", fmt.Errorf("%s: expected panic, got %v\n%s", exe, err, out)
	}
	text := strings.ReplaceAll(string(out), "\r\n", "\n")
	if needsFolder {
		if strings.Count(text, "go2rust: Go positions are unavailable.") != 1 ||
			!strings.Contains(text, "--release") || !strings.Contains(text, ".:0 false\n") || !strings.Contains(text, "in defer false\n") ||
			strings.Contains(text, "runtime.gopanic") || strings.Contains(text, "runtime.goexit") || strings.Contains(text, ".s:") || strings.Contains(text, "main.go:") ||
			!strings.Contains(text, "panic: runtime error: index out of range") {
			return "", fmt.Errorf("expected one warning and no invented location after moving %s\n%s", exe, text)
		}
		return "reported missing debug information once", nil
	}
	m := regexp.MustCompile(`(?s)^([^\n]+\n[^\n]+\nin defer true)\npanic: .*?\n(main\.main)\([^\n]*\n\s+[^\n]*?(main\.go:\d+)`).FindStringSubmatch(text)
	if m == nil {
		return "", fmt.Errorf("%s: missing caller, log or panic position\n%s", exe, out)
	}
	return strings.Join(m[1:], " "), nil
}
