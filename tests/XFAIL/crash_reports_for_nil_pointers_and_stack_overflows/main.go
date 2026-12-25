package main

import (
	"bytes"
	"errors"
	"fmt"
	"os"
	"os/exec"
	"regexp"
	"runtime"
	"strings"
	"sync/atomic"
	"time"
)

type node struct {
	next *node
	pad  [6]int
	n    int
}

type loud struct{}

func (loud) Error() string { return fmt.Sprint(deep(0)) }

func deep(n int) int {
	var pad [64]int
	pad[n%64] = n
	return deep(n+1) + pad[(n+1)%64]
}

var reached atomic.Int64

func climbs(n int) int {
	var pad [64]int
	pad[n%64] = n
	if n == 60000 {
		reached.Store(1)
	}
	return climbs(n+1) + pad[(n+1)%64]
}

func wide(n int) int {
	var pad [20000]int
	pad[n%64] = n
	return wide(n+1) + pad[(n+1)%64]
}

func returns(n int) int {
	if n == 0 {
		return 0
	}
	return returns(n-1) + 1
}

func recovered(f func()) {
	defer func() { fmt.Println("recovered", recover()) }()
	f()
}

var none *node

var crashes = []struct {
	name string
	run  func()
}{
	{"overflow with wide frames", func() { go wide(0); select {} }},
	{"overflow under a recover", func() { recovered(func() { deep(0) }) }},
	{"overflow in a deferred call", func() { defer deep(0); panic("first") }},
	{"overflow in an Error method", func() { panic(loud{}) }},
	{"overflow while another collects", func() {
		go func() {
			for reached.Load() == 0 {
				runtime.Gosched()
			}
			for {
				runtime.GC()
			}
		}()
		go climbs(0)
		select {}
	}},
	{"deep recursion that returns", func() {
		fmt.Println(returns(1000000))
		done := make(chan int)
		go func() { done <- returns(500000) }()
		fmt.Println(<-done)
	}},
	{"nil read", func() { fmt.Println(none.n) }},
	{"nil write in a goroutine", func() { go func() { none.n = 1 }(); time.Sleep(time.Minute) }},
	{"nil recovered, then another panic", func() { recovered(func() { fmt.Println(none.n) }); panic("second") }},
	{"nil panicked again", func() { defer func() { panic(recover()) }(); fmt.Println(none.next.n) }},
	{"nil replaced", func() { defer func() { panic("replaced") }(); fmt.Println(none.n) }},
	{"nil recovered inside another panic", func() {
		defer func() { recovered(func() { fmt.Println(none.n) }) }()
		panic("outer")
	}},
	{"nil function", func() { var f func(); f() }},
	{"nil map", func() { var m map[string]int; m["a"] = 1 }},
	{"exit during a nil panic", func() { defer os.Exit(4); fmt.Println(none.n) }},
}

var (
	address = regexp.MustCompile(`(addr|pc)=0x[0-9a-f]+`)
	stack   = regexp.MustCompile(`(?m)^runtime: .*stack=\[0x[0-9a-f]+, 0x[0-9a-f]+\]$`)
)

func signal() string {
	switch {
	case runtime.GOOS == "windows":
		return "[signal 0xc0000005 code=0x0 "
	case runtime.GOOS == "darwin" && runtime.GOARCH == "arm64":
		return "[signal SIGSEGV: segmentation violation code=0x2 "
	default:
		return "[signal SIGSEGV: segmentation violation code=0x1 "
	}
}

func report(text string) string {
	text, _, _ = strings.Cut(text, "\n\ngoroutine ")
	text, _, _ = strings.Cut(text, "\n\nruntime stack:")
	text = strings.ReplaceAll(text, signal(), "[this system's signal ")
	return strings.TrimSpace(stack.ReplaceAllString(address.ReplaceAllString(text, "$1"), "runtime: stack"))
}

func main() {
	if len(os.Args) > 1 {
		for _, c := range crashes {
			if c.name == os.Args[1] {
				fmt.Println("printed before the crash")
				c.run()
			}
		}
		return
	}
	for _, c := range crashes {
		var out, errs bytes.Buffer
		cmd := exec.Command(os.Args[0], c.name)
		cmd.Stdout, cmd.Stderr = &out, &errs
		code := 0
		if exit, ok := errors.AsType[*exec.ExitError](cmd.Run()); ok {
			code = exit.ExitCode()
		}
		fmt.Printf("%s: exit %d\n%s%s\n", c.name, code, out.String(), report(errs.String()))
	}
}
