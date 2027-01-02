package main

import (
	"context"
	"fmt"
	"iter"
	"os"
	"os/exec"
	"runtime/debug"
	"runtime/pprof"
	"strings"
)

func header() string {
	first, _, _ := strings.Cut(string(debug.Stack()), "\n")
	_, state, _ := strings.Cut(first, "[")
	return state
}

func in(what string, f func()) {
	done := make(chan bool)
	go func() {
		defer close(done)
		f()
	}()
	<-done
	fmt.Println(what, "done")
}

func labeled(f func(), labels ...string) {
	pprof.Do(context.Background(), pprof.Labels(labels...), func(context.Context) { f() })
}

func crash() {
	labeled(func() {
		done := make(chan bool)
		go func() { panic("labeled") }()
		<-done
	}, "request", "/index.html", "user name", "x")
}

func main() {
	if len(os.Args) > 1 {
		crash()
	}
	fmt.Println(header())
	labeled(func() { fmt.Println(header()) }, "b", "2", "a", "1")
	labeled(func() { fmt.Println(header()) }, "a.b/c_D9", "", "", "empty")
	labeled(func() { fmt.Println(header()) }, "sp ace", "q\"\\\n\r\t\x01\x7e\x7fé\u202e\ufffd\U0001F600\xff\xe2\x82", "-", "é")
	labeled(func() {
		in("a goroutine", func() {
			fmt.Println(header())
			labeled(func() { fmt.Println(header()) }, "inner", "1")
			fmt.Println(header())
			in("its own", func() { fmt.Println(header()) })
			pprof.SetGoroutineLabels(context.Background())
			fmt.Println(header())
		})
		next, stop := iter.Pull(func(yield func(string) bool) { yield(header()) })
		fmt.Println(next())
		stop()
		fmt.Println(header())
	}, "outer", "yes")
	fmt.Println(header())
	labeled(func() {
		for _, settings := range []string{"tracebacklabels=0", "tracebacklabels=1", "panicnil=1", "tracebacklabels=1"} {
			os.Setenv("GODEBUG", settings)
			fmt.Println(settings, header())
		}
		os.Unsetenv("GODEBUG")
		fmt.Println(header())
	}, "set", "while running")
	for _, settings := range []string{"", "tracebacklabels=0", "tracebacklabels=1"} {
		command := exec.Command(os.Args[0], "crash")
		command.Env = append(os.Environ(), "GODEBUG="+settings)
		out, err := command.CombinedOutput()
		for line := range strings.Lines(string(out)) {
			if state, ok := strings.CutPrefix(line, "goroutine "); ok {
				_, state, _ = strings.Cut(state, "[")
				fmt.Print(settings, ": ", state)
				break
			}
		}
		fmt.Println(err)
	}
}
