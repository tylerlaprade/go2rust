package main

import (
	"bytes"
	"debug/elf"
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
	target := filepath.Join(dir, "target")
	for _, profile := range []string{"debug", "release"} {
		if err := compile(crate, dir, profile, want); err != nil {
			return err
		}
	}
	root := filepath.Dir(filepath.Dir(crate))
	if err := build(exec.Command("go", "build", "-o", reference, filepath.Join(root, "edit", "main.go"))); err != nil {
		return err
	}
	edited, err := positions(reference, false)
	if err != nil {
		return err
	}
	if edited == want {
		return errors.New("the edit did not change Go's positions")
	}
	if err := rebuild(root, crate, dir, edited); err != nil {
		return err
	}
	if err := os.RemoveAll(target); err != nil {
		return err
	}
	for _, profile := range []string{"debug", "release", "rebuilt"} {
		if profile == "rebuilt" {
			want = edited
		}
		exe := filepath.Join(dir, host.Executable(profile))
		needsFolder := profile == "debug" && (runtime.GOOS == "darwin" || runtime.GOOS == "windows")
		got, err := positions(exe, needsFolder)
		if err != nil {
			return err
		}
		if !needsFolder && got != want {
			return fmt.Errorf("%s after moving: got %q, Go printed %q", profile, got, want)
		}
		if profile != "debug" && runtime.GOOS == "linux" {
			if err := checkReleaseSections(exe); err != nil {
				return fmt.Errorf("%s: %w", profile, err)
			}
			stripped := filepath.Join(dir, profile+"-stripped")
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

func checkReleaseSections(exe string) error {
	image, err := elf.Open(exe)
	if err != nil {
		return err
	}
	defer image.Close()
	if image.Section("go_pc") == nil {
		return errors.New("missing Go position table")
	}
	if image.SectionByType(elf.SHT_SYMTAB) != nil {
		return errors.New("release executable still has its symbol table")
	}
	for _, section := range image.Sections {
		if strings.HasPrefix(section.Name, ".debug_") || strings.HasPrefix(section.Name, ".zdebug_") {
			return fmt.Errorf("release executable still has %s", section.Name)
		}
	}
	return nil
}

func rebuild(root, crate, dir, want string) (err error) {
	edited := filepath.Join(root, "edited", filepath.Base(crate))
	for _, name := range []string{"main_go.rs", "main_go.lines"} {
		file := filepath.Join(crate, name)
		before, readErr := os.ReadFile(file)
		if readErr != nil {
			return readErr
		}
		after, readErr := os.ReadFile(filepath.Join(edited, name))
		if readErr != nil {
			return readErr
		}
		if bytes.Equal(before, after) {
			continue
		}
		defer func() { err = errors.Join(err, os.WriteFile(file, before, 0o644)) }()
		if err := os.WriteFile(file, after, 0o644); err != nil {
			return err
		}
	}
	return compile(crate, dir, "rebuilt", want)
}

func compile(crate, dir, profile, want string) error {
	target := filepath.Join(dir, "target")
	cmd := exec.Command("cargo", "build", "-q", "--target-dir", target)
	cmd.Dir = crate
	mode := "debug"
	if profile != "debug" {
		cmd.Args = append(cmd.Args, "--release")
		mode = "release"
	}
	stats := filepath.Join(dir, profile+".stats")
	cmd.Env = append(os.Environ(), "CARGO_INCREMENTAL=0", "GO2RUST_LINK_STATS="+stats)
	if report, err := cmd.CombinedOutput(); err != nil {
		return fmt.Errorf("%s build failed: %w\n%s", profile, err, report)
	}
	if profile == "rebuilt" && runtime.GOOS != "windows" {
		report, err := os.ReadFile(stats)
		if err != nil {
			return err
		}
		if !strings.Contains(string(report), ", fill ") {
			return fmt.Errorf("the rebuild did not fill the reserved position table: %s", report)
		}
	}
	product := filepath.Join(target, mode, host.Executable(filepath.Base(crate)))
	if mode == "release" {
		info, statErr := os.Stat(strings.TrimSuffix(product, ".exe") + ".pdb")
		if statErr != nil {
			return statErr
		}
		fmt.Println(profile, "PDB bytes", info.Size())
	}
	got, err := positions(product, false)
	if err != nil {
		return err
	}
	if got != want {
		return fmt.Errorf("%s in place: got %q, Go printed %q", profile, got, want)
	}
	fmt.Println(profile, "in place", got)
	return os.Rename(product, filepath.Join(dir, host.Executable(profile)))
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
