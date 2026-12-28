package main

import (
	"bytes"
	"errors"
	"fmt"
	"os"
	"os/exec"
	"runtime/debug"
	"strings"
	"sync/atomic"
	"time"
)

const (
	together = 3
	rounds   = 3
	limit    = 1 << 26
)

func deeper(n int) int {
	var a [512]int
	a[n%512] = n
	return deeper(n+1) + a[(n+1)%512]
}

func overflowTogether() {
	debug.SetMaxStack(limit)
	var ready atomic.Int32
	for range together {
		go func() {
			ready.Add(1)
			for ready.Load() < together {
			}
			fmt.Println(deeper(0))
		}()
	}
	select {}
}

func overflow() string {
	cmd := exec.Command(os.Args[0], "overflow")
	var out, errs bytes.Buffer
	cmd.Stdout, cmd.Stderr = &out, &errs
	if err := cmd.Start(); err != nil {
		return err.Error()
	}
	late := time.AfterFunc(20*time.Second, func() { cmd.Process.Kill() })
	defer late.Stop()
	end := "exit 0"
	if err := cmd.Wait(); err != nil {
		var exit *exec.ExitError
		if !errors.As(err, &exit) {
			return err.Error()
		}
		end = exit.Error()
	}
	report := errs.String()
	for _, line := range []string{
		fmt.Sprintf("runtime: goroutine stack exceeds %d-byte limit\n", limit),
		"\nfatal error: stack overflow\n",
	} {
		if !strings.Contains(report, line) {
			end += fmt.Sprintf(", without %q", line)
		}
	}
	for _, wrong := range []string{"SIGSEGV", "SIGBUS", "unexpected fault"} {
		if strings.Contains(report, wrong) {
			end += ", with " + wrong
		}
	}
	return end + ", printed " + fmt.Sprintf("%q", out.String())
}

func main() {
	if len(os.Args) > 1 {
		overflowTogether()
	}
	for range rounds {
		fmt.Println(overflow())
	}
}
