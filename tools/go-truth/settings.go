package main

import (
	"bytes"
	"context"
	"encoding/hex"
	"errors"
	"fmt"
	"io/fs"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strconv"
	"strings"
	"time"
)

type settings struct {
	exitStatus       int
	controlledPath   bool
	environment      string
	argument         string
	workingDirectory string
	entry            string
	symlink          string
	symlinkTarget    string
	translatedLimit  time.Duration
}

var settingLine = regexp.MustCompile(`^\s*([a-z0-9_]+)\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s#]*))`)

func readSettings(dir string) (settings, error) {
	var s settings
	text, err := os.ReadFile(filepath.Join(dir, ".go2rust.toml"))
	if errors.Is(err, fs.ErrNotExist) {
		return s, nil
	}
	if err != nil {
		return s, err
	}
	for line := range strings.Lines(string(text)) {
		match := settingLine.FindStringSubmatch(line)
		if match == nil {
			continue
		}
		if err := s.set(match[1], match[2]+match[3]+match[4]); err != nil {
			return s, fmt.Errorf(".go2rust.toml: %s: %w", match[1], err)
		}
	}
	return s, nil
}

func (s *settings) set(key, value string) (err error) {
	name, bytes, _ := strings.Cut(value, "=")
	switch key {
	case "exit_status":
		s.exitStatus, err = strconv.Atoi(value)
	case "controlled_path_lookup":
		s.controlledPath = value == "true"
	case "raw_env_hex":
		s.environment, err = decode(bytes)
		s.environment = name + "=" + s.environment
	case "raw_argv_hex":
		s.argument, err = decode(value)
	case "raw_cwd_hex":
		s.workingDirectory, err = decode(value)
	case "raw_cwd_entry_hex":
		s.entry, err = decode(value)
	case "raw_cwd_symlink_hex":
		s.symlink, err = decode(name)
		if err == nil {
			s.symlinkTarget, err = decode(bytes)
		}
	case "translated_timeout":
		s.translatedLimit, err = time.ParseDuration(value)
	case "non_utf8_file_names", "source_stdlib_packages", "external_packages", "test_timeout", "test_alone":
	default:
		err = errors.New("go-truth does not know this setting; teach it what the program needs")
	}
	return err
}

func (s settings) checkStatus(status int, printed []byte) error {
	if status == s.exitStatus {
		return nil
	}
	return fmt.Errorf("the program ends with status %d, and the fixture says %d\n%s", status, s.exitStatus, printed)
}

func (s settings) comparable(printed []byte) []byte {
	if s.exitStatus == 0 {
		return printed
	}
	return withoutPanicTrace(printed)
}

func decode(digits string) (string, error) {
	raw, err := hex.DecodeString(digits)
	if err == nil && len(raw) == 0 {
		err = errors.New("no bytes")
	}
	return string(raw), err
}

func nearTheLimit(name string, took, timeout time.Duration) string {
	if took <= timeout/2 {
		return ""
	}
	return fmt.Sprintf("%s took %.1f of the %v seconds a run may take\n", name, took.Seconds(), timeout.Seconds())
}

func (s settings) run(program, dir, place string, timeout time.Duration) (printed []byte, status int, err error) {
	ctx, cancel := context.WithTimeout(context.Background(), timeout)
	defer cancel()
	own := filepath.Join(place, filepath.Base(dir))
	if err := os.CopyFS(own, os.DirFS(dir)); err != nil {
		return nil, 0, fmt.Errorf("copy the fixture: %w", err)
	}
	cmd := exec.CommandContext(ctx, program)
	cmd.WaitDelay = time.Second
	cmd.Cancel = func() error { return sampleThenKill(cmd.Process, place, os.Stderr) }
	cmd.Dir = own
	if s.argument != "" {
		cmd.Args = append(cmd.Args, s.argument)
	}
	if s.environment != "" {
		cmd.Env = append(cmd.Environ(), s.environment)
	}
	if s.controlledPath {
		extra, err := controlledPath(place)
		if err != nil {
			return nil, 0, err
		}
		cmd.Env = append(cmd.Environ(), extra...)
	}
	if s.workingDirectory != "" {
		cmd.Dir, err = s.makeWorkingDirectory(place)
		if err != nil {
			return nil, 0, err
		}
	}
	input, err := os.Open(filepath.Join(dir, "stdin.txt"))
	if err == nil {
		defer input.Close()
		cmd.Stdin = input
	} else if !errors.Is(err, fs.ErrNotExist) {
		return nil, 0, err
	}
	var output bytes.Buffer
	cmd.Stdout = &output
	cmd.Stderr = &output
	started := time.Now()
	err = cmd.Run()
	fmt.Fprint(os.Stderr, nearTheLimit(filepath.Base(dir), time.Since(started), timeout))
	if ctx.Err() != nil {
		return output.Bytes(), 0, &wrongProgram{fmt.Errorf("the program is still running after %v", timeout)}
	}
	if err != nil {
		status, err = exitStatus(err)
		if _, exited := errors.AsType[*exec.ExitError](err); exited {
			err = &wrongProgram{err}
		}
	}
	return output.Bytes(), status, err
}

func (s settings) makeWorkingDirectory(place string) (string, error) {
	dir := filepath.Join(place, "cwd-"+s.workingDirectory)
	if err := os.Mkdir(dir, 0o755); err != nil {
		return "", err
	}
	if s.entry != "" {
		if err := os.WriteFile(filepath.Join(dir, s.entry), nil, 0o644); err != nil {
			return "", err
		}
	}
	if s.symlink != "" {
		if err := os.Symlink(s.symlinkTarget, filepath.Join(dir, s.symlink)); err != nil {
			return "", err
		}
	}
	return dir, nil
}

func controlledPath(place string) ([]string, error) {
	first := filepath.Join(place, "path-first")
	second := filepath.Join(place, "path-second")
	for _, dir := range []string{first, second} {
		if err := os.Mkdir(dir, 0o755); err != nil {
			return nil, err
		}
	}
	commands := []struct {
		path string
		mode os.FileMode
	}{
		{filepath.Join(first, "go2rust-path-first"), 0o755},
		{filepath.Join(second, "go2rust-path-first"), 0o755},
		{filepath.Join(first, "go2rust-path-fallback"), 0o644},
		{filepath.Join(second, "go2rust-path-fallback"), 0o755},
	}
	for _, command := range commands {
		if err := os.WriteFile(command.path, []byte("#!/bin/sh\nexit 0\n"), command.mode); err != nil {
			return nil, err
		}
	}
	return []string{
		"GO2RUST_TEST_PATH_FIRST=" + first,
		"GO2RUST_TEST_PATH_SECOND=" + second,
		"PATH=" + strings.Join([]string{first, second, os.Getenv("PATH")}, string(os.PathListSeparator)),
	}, nil
}
