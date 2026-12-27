package main

import (
	"bytes"
	"errors"
	"fmt"
	"os"
	"os/exec"
	"regexp"
	"runtime"
	"strconv"
	"strings"
	"sync/atomic"
	"time"
	"unsafe"
)

type node struct {
	next  *node
	pad   [6]int
	n     int
	small byte
}

func deep(n int) int {
	var pad [64]int
	pad[n%64] = n
	return deep(n+1) + pad[(n+1)%64]
}

const reportEvery = 100

var nearTheEnd, collections atomic.Int64

func climbs(n, almost int) int {
	var pad [64]int
	pad[n%64] = n
	switch {
	case almost == 0 && n%reportEvery == 0:
		fmt.Println(n)
	case n == almost:
		nearTheEnd.Store(1)
		for collections.Load() == 0 {
		}
	}
	return climbs(n+1, almost) + pad[(n+1)%64]
}

func deepest() int {
	out, _ := exec.Command(os.Args[0], "climb").Output()
	lines := strings.Fields(string(out))
	n, err := strconv.Atoi(lines[len(lines)-1])
	if err != nil {
		panic(err)
	}
	return n
}

func wide(n int) int {
	var pad [6000]int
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

var whole node

var crashes = []struct {
	name string
	run  func()
}{
	{"overflow with wide frames", func() { go wide(0); select {} }},
	{"overflow under a recover", func() { recovered(func() { deep(0) }) }},
	{"overflow while another collects", func() {
		almost, err := strconv.Atoi(os.Args[2])
		if err != nil {
			panic(err)
		}
		go func() {
			for nearTheEnd.Load() == 0 {
				runtime.Gosched()
			}
			for {
				runtime.GC()
				collections.Add(1)
			}
		}()
		go climbs(0, almost)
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
	{"nil write of a whole struct", func() { *none = whole }},
	{"nil read before a pointer is written", func() { none.next = &whole }},
	{"nil read before an element is written", func() { none.pad[len(os.Args)] = 1 }},
	{"nil read before a number is added to", func() { none.small += byte(len(os.Args)) }},
	{"nil recovered, then another panic", func() { recovered(func() { fmt.Println(none.n) }); panic("second") }},
	{"nil panicked again", func() { defer func() { panic(recover()) }(); fmt.Println(none.next.n) }},
	{"nil replaced", func() { defer func() { panic("replaced") }(); fmt.Println(none.n) }},
	{"nil recovered inside another panic", func() {
		defer func() { recovered(func() { fmt.Println(none.n) }) }()
		panic("outer")
	}},
	{"nil function", func() { var f func(); f() }},
	{"nil map", func() { var m map[string]int; m["a"] = 1 }},
	{"store in a function without a frame", func() { *(*int)(unsafe.Pointer(uintptr(0x7fff0000))) = 1 }},
	{"exit during a nil panic", func() { defer os.Exit(4); fmt.Println(none.n) }},
}

var (
	address = regexp.MustCompile(`(addr|pc)=0x[0-9a-f]+`)
	caller  = regexp.MustCompile(`(?m)^(main\.[^(\n]*)\(`)
	stack   = regexp.MustCompile(`(?m)^runtime: .*stack=\[0x[0-9a-f]+, 0x[0-9a-f]+\]$`)
)

func signal(crash string) string {
	switch {
	case runtime.GOOS == "windows" && (strings.HasPrefix(crash, "nil write") || strings.HasPrefix(crash, "store")):
		return "[signal 0xc0000005 code=0x1 "
	case runtime.GOOS == "windows":
		return "[signal 0xc0000005 code=0x0 "
	case runtime.GOOS == "darwin" && runtime.GOARCH == "arm64":
		return "[signal SIGSEGV: segmentation violation code=0x2 "
	default:
		return "[signal SIGSEGV: segmentation violation code=0x1 "
	}
}

func report(crash, text string) string {
	if strings.HasPrefix(crash, "store") {
		for _, c := range caller.FindAllStringSubmatch(text, -1) {
			text = "in " + c[1] + "\n" + text
		}
	}
	text, _, _ = strings.Cut(text, "\n\ngoroutine ")
	text, _, _ = strings.Cut(text, "\n\nruntime stack:")
	text = strings.ReplaceAll(text, signal(crash), "[this system's signal ")
	return strings.TrimSpace(stack.ReplaceAllString(address.ReplaceAllString(text, "$1"), "runtime: stack"))
}

func main() {
	if len(os.Args) > 1 {
		if os.Args[1] == "climb" {
			go climbs(0, 0)
			select {}
		}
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
		if c.name == "overflow while another collects" {
			cmd.Args = append(cmd.Args, strconv.Itoa(deepest()/20*19))
		}
		cmd.Stdout, cmd.Stderr = &out, &errs
		code := 0
		if exit, ok := errors.AsType[*exec.ExitError](cmd.Run()); ok {
			code = exit.ExitCode()
		}
		fmt.Printf("%s: exit %d\n%s%s\n", c.name, code, out.String(), report(c.name, errs.String()))
	}
}
