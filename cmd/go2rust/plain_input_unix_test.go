//go:build unix

package main

import (
	"bufio"
	"os"
	"path/filepath"
	"syscall"
	"testing"
	"time"
)

func TestPlainInputThatIsNotReady(t *testing.T) {
	inGo, inRust := bothPrograms(t, "input", "lines_until")
	for _, program := range []string{inGo, inRust} {
		var in, out [2]int
		for _, pipe := range []*[2]int{&in, &out} {
			if err := syscall.Pipe(pipe[:]); err != nil {
				t.Fatal(err)
			}
			for _, end := range pipe {
				syscall.CloseOnExec(end)
			}
		}
		if err := syscall.SetNonblock(in[0], true); err != nil {
			t.Fatal(err)
		}
		pid, err := syscall.ForkExec(program, []string{program}, &syscall.ProcAttr{Files: []uintptr{uintptr(in[0]), uintptr(out[1]), uintptr(out[1])}})
		if err != nil {
			t.Fatal(err)
		}
		syscall.Close(in[0])
		syscall.Close(out[1])
		keys, printed := os.NewFile(uintptr(in[1]), "keys"), bufio.NewReader(os.NewFile(uintptr(out[0]), "printed"))
		line := func(want string) {
			if got, err := printed.ReadString('\n'); got != want {
				t.Errorf("%s printed %q, not %q: %v", filepath.Base(program), got, want, err)
			}
		}
		keys.WriteString("a\n")
		line("lines? got a\n")
		time.Sleep(200 * time.Millisecond)
		keys.WriteString("stop\n")
		line("got stop\n")
		line("no error\n")
		keys.Close()
		if _, err := syscall.Wait4(pid, nil, 0, nil); err != nil {
			t.Fatal(err)
		}
	}
}
