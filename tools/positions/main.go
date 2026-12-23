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
)

func main() {
	log.SetFlags(0)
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
	suffix := ""
	if runtime.GOOS == "windows" {
		suffix = ".exe"
	}
	reference := filepath.Join(dir, "reference"+suffix)
	if err := build(exec.Command("go", "build", "-o", reference, "./tools/testdata/positions")); err != nil {
		return err
	}
	want, err := positions(reference)
	if err != nil {
		return err
	}
	for _, profile := range []string{"debug", "release"} {
		target := filepath.Join(dir, "target")
		cmd := exec.Command("cargo", "build", "-q", "--target-dir", target)
		if profile == "release" {
			cmd.Args = append(cmd.Args, "--release")
		}
		cmd.Dir = crate
		cmd.Env = append(os.Environ(), "RUSTFLAGS=-Awarnings", "CARGO_INCREMENTAL=0")
		if err := build(cmd); err != nil {
			return err
		}
		exe := filepath.Join(dir, profile+suffix)
		if err := os.Rename(filepath.Join(target, profile, filepath.Base(crate)+suffix), exe); err != nil {
			return err
		}
		if err := os.RemoveAll(target); err != nil {
			return err
		}
		got, err := positions(exe)
		if err != nil {
			return err
		}
		if got != want {
			return fmt.Errorf("%s after moving: got %q, Go printed %q", profile, got, want)
		}
		fmt.Println(profile, got)
	}
	return nil
}

func positions(exe string) (string, error) {
	cmd := exec.Command(exe)
	cmd.Dir = filepath.Dir(exe)
	out, err := cmd.CombinedOutput()
	var status *exec.ExitError
	if !errors.As(err, &status) || status.ExitCode() != 2 {
		return "", fmt.Errorf("%s: expected panic, got %v\n%s", exe, err, out)
	}
	text := strings.ReplaceAll(string(out), "\r\n", "\n")
	m := regexp.MustCompile(`(?s)^([^\n]+\n[^\n]+)\npanic: .*?\n(main\.main)\([^\n]*\n\s+[^\n]*?(main\.go:\d+)`).FindStringSubmatch(text)
	if m == nil {
		return "", fmt.Errorf("%s: missing caller, log or panic position\n%s", exe, out)
	}
	return strings.Join(m[1:], " "), nil
}
