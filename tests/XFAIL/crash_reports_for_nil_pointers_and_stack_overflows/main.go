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
	name  string
	times int
	run   func()
}{
	{"overflow with wide frames", 1, func() { go wide(0); select {} }},
	{"overflow under a recover", 1, func() { recovered(func() { deep(0) }) }},
	{"overflow in a deferred call", 1, func() { defer deep(0); panic("first") }},
	{"overflow in an Error method", 1, func() { panic(loud{}) }},
	{"overflow while another collects", 4, func() {
		go func() {
			for {
				runtime.GC()
			}
		}()
		go deep(0)
		select {}
	}},
	{"deep recursion that returns", 1, func() {
		fmt.Println(returns(1000000))
		done := make(chan int)
		go func() { done <- returns(500000) }()
		fmt.Println(<-done)
	}},
	{"nil read", 1, func() { fmt.Println(none.n) }},
	{"nil write in a goroutine", 1, func() { go func() { none.n = 1 }(); time.Sleep(time.Minute) }},
	{"nil recovered, then another panic", 1, func() { recovered(func() { fmt.Println(none.n) }); panic("second") }},
	{"nil panicked again", 1, func() { defer func() { panic(recover()) }(); fmt.Println(none.next.n) }},
	{"nil replaced", 1, func() { defer func() { panic("replaced") }(); fmt.Println(none.n) }},
	{"nil recovered inside another panic", 1, func() {
		defer func() { recovered(func() { fmt.Println(none.n) }) }()
		panic("outer")
	}},
	{"nil function", 1, func() { var f func(); f() }},
	{"nil map", 1, func() { var m map[string]int; m["a"] = 1 }},
	{"exit during a nil panic", 1, func() { defer os.Exit(4); fmt.Println(none.n) }},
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
		for range c.times {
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
}
