package main

import (
	"bytes"
	"errors"
	"fmt"
	"os"
	"os/exec"
	"os/signal"
	"runtime/debug"
	"strings"
	"syscall"
	"time"
)

func deeper(n int) int {
	var a [64]int
	a[n%64] = n
	return deeper(n+1) + a[(n+1)%64] + a[n*7%64]
}

func overflow() {
	debug.SetMaxStack(1 << 22)
	go func() { fmt.Println(deeper(0)) }()
	select {}
}

var both = []os.Signal{syscall.SIGSEGV, syscall.SIGBUS}

var others = func() (all []os.Signal) {
	for s := syscall.Signal(1); s < 65; s++ {
		if s != syscall.SIGCHLD {
			all = append(all, s)
		}
	}
	return
}()

var told = []struct {
	name string
	tell func(c chan os.Signal)
}{
	{"nothing", func(c chan os.Signal) {}},
	{"notify", func(c chan os.Signal) { signal.Notify(c, both...) }},
	{"notify all", func(c chan os.Signal) { signal.Notify(c) }},
	{"ignore", func(c chan os.Signal) { signal.Ignore(both...) }},
	{"ignore all but SIGCHLD", func(chan os.Signal) { signal.Ignore(others...) }},
}

func message(report string) string {
	last := ""
	for line := range strings.Lines(report) {
		line = strings.TrimSpace(line)
		if strings.HasPrefix(line, "goroutine ") {
			break
		}
		if strings.HasPrefix(line, "panic: ") || strings.HasPrefix(line, "fatal error: ") {
			last, _, _ = strings.Cut(line, " [recovered")
		}
	}
	return last
}

func run(cmd *exec.Cmd) string {
	var out, errs bytes.Buffer
	cmd.Stdout, cmd.Stderr = &out, &errs
	late := time.AfterFunc(20*time.Second, func() { cmd.Process.Kill() })
	defer late.Stop()
	end := "exit 0"
	if exit, ok := errors.AsType[*exec.ExitError](cmd.Run()); ok {
		end = strings.TrimSuffix(exit.String(), " (core dumped)")
	}
	return strings.TrimSpace(out.String() + message(errs.String()) + "\n" + end)
}

func main() {
	if len(os.Args) == 2 {
		for _, t := range told {
			if t.name == os.Args[1] {
				t.tell(make(chan os.Signal, 1000))
			}
		}
		overflow()
	}
	for _, t := range told {
		fmt.Printf("== overflow after %s\n%s\n", t.name, run(exec.Command(os.Args[0], t.name)))
	}
}
