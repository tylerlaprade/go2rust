package main

import (
	"encoding/json"
	"errors"
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"slices"
)

func format() error {
	args := os.Args[1:]
	switch os.Getenv("TEST_FORMATTER") {
	case "different version":
		if slices.Equal(args, []string{"--version"}) {
			fmt.Println("another rustfmt")
			return nil
		}
		args = append([]string{"--config", "max_width=60"}, args...)
	case "fail":
		return errors.New("formatter failed")
	case "second translator":
		if !slices.Equal(args, []string{"--version"}) {
			if err := translateDuringFormatting(); err != nil {
				return err
			}
		}
	default:
		return errors.New("unknown formatter test")
	}
	cmd := exec.Command(os.Getenv("REAL_FORMATTER"), args...)
	cmd.Stdin, cmd.Stdout, cmd.Stderr = os.Stdin, os.Stdout, os.Stderr
	return cmd.Run()
}

func translateDuringFormatting() error {
	dir := os.Getenv("SCENE")
	if err := os.Mkdir(filepath.Join(dir, "started"), 0o700); err != nil {
		if errors.Is(err, os.ErrExist) {
			return nil
		}
		return err
	}
	var args []string
	if err := json.Unmarshal([]byte(os.Getenv("SECOND_COMMAND")), &args); err != nil {
		return err
	}
	cmd := exec.Command(args[0], args[1:]...)
	cmd.Env = append(os.Environ(), "PATH="+os.Getenv("ORIGINAL_PATH"))
	cmd.Stderr = os.Stderr
	if err := cmd.Run(); err != nil {
		return err
	}
	return os.WriteFile(filepath.Join(dir, "finished"), nil, 0o600)
}
