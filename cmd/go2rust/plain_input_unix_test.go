//go:build unix

package main

import (
	"bufio"
	"context"
	"io"
	"os"
	"os/exec"
	"strings"
	"syscall"
	"testing"
	"time"
)

func TestPlainInputThatIsNotReady(t *testing.T) {
	inGo, inRust := bothPrograms(t, "input", "lines_until")
	for _, program := range []string{inGo, inRust} {
		var pipe [2]int
		if err := syscall.Pipe(pipe[:]); err != nil {
			t.Fatal(err)
		}
		for _, fd := range pipe {
			syscall.CloseOnExec(fd)
		}
		input, keys := os.NewFile(uintptr(pipe[0]), "input"), os.NewFile(uintptr(pipe[1]), "keys")
		defer input.Close()
		defer keys.Close()
		if err := syscall.SetNonblock(pipe[0], true); err != nil {
			t.Fatal(err)
		}
		if _, err := keys.WriteString("a\n"); err != nil {
			t.Fatal(err)
		}
		ctx, cancel := context.WithTimeout(t.Context(), 10*time.Second)
		defer cancel()
		cmd := exec.CommandContext(ctx, program)
		cmd.Stdin = input
		var stderr strings.Builder
		cmd.Stderr = &stderr
		output, err := cmd.StdoutPipe()
		if err != nil {
			t.Fatal(err)
		}
		if err := cmd.Start(); err != nil {
			t.Fatal(err)
		}
		printed := bufio.NewReader(output)
		if line, err := printed.ReadString('\n'); err != nil || line != "lines? got a\n" {
			t.Errorf("%s: %q, %v", program, line, err)
		}
		if program == inGo {
			if _, err := keys.WriteString("stop\n"); err != nil {
				t.Error(err)
			}
		}
		rest, err := io.ReadAll(printed)
		if err != nil {
			t.Fatal(err)
		}
		if err := cmd.Wait(); err != nil {
			t.Fatal(err)
		}
		if program == inGo {
			if string(rest) != "got stop\nno error\n" || stderr.Len() != 0 {
				t.Errorf("Go: stdout %q stderr %q", rest, stderr.String())
			}
		} else if msg, ok := strings.CutPrefix(stderr.String(), "failed to read: "); len(rest) != 0 || !ok || strings.TrimSpace(msg) == "" {
			t.Errorf("Rust: stdout %q stderr %q", rest, stderr.String())
		}
	}
}
