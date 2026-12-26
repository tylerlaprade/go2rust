package main

import (
	"bytes"
	"errors"
	"fmt"
	"os"
	"os/exec"
	"regexp"
	"runtime"
	"runtime/debug"
	"strings"
	"syscall"
	"unsafe"
)

type addressed interface {
	error
	Addr() uintptr
}

var data []byte
var size = syscall.Getpagesize()

type big struct {
	pad  [1 << 14]byte
	last int
}

func fault(what string, do func()) {
	defer func() {
		r := recover()
		var at addressed
		e, isError := r.(error)
		_, isRuntime := r.(runtime.Error)
		if isError && errors.As(e, &at) {
			offset := int(at.Addr() - uintptr(unsafe.Pointer(&data[0])))
			fmt.Printf("%s: %v (%T) %v, in the closed page: %v", what, r, r, isRuntime, offset >= size && offset < 2*size)
			if what != "copy" {
				fmt.Print(" at ", offset-size)
			}
			fmt.Println()
			return
		}
		fmt.Printf("%s: %v (%T) %v\n", what, r, r, isRuntime)
	}()
	do()
	fmt.Println(what, "went on")
}

func partial(dst, src []byte) (n int) {
	defer func() { recover() }()
	for i := range src {
		dst[i] = src[i]
		n++
	}
	return n
}

func counted(src []byte) (sum, n int) {
	defer func() { recover() }()
	for _, b := range src {
		sum += int(b)
		n++
	}
	return
}

func nested(depth int) (s string) {
	defer func() {
		if r := recover(); r != nil {
			s = fmt.Sprint(depth, " ", s, "again")
			if depth > 0 {
				s += nested(depth - 1)
			}
		}
	}()
	data[size+depth] = 1
	return "no"
}

func main() {
	data, _ = syscall.Mmap(-1, 0, 2*size, syscall.PROT_READ|syscall.PROT_WRITE, syscall.MAP_ANON|syscall.MAP_PRIVATE)
	for i := range data {
		data[i] = byte(i)
	}
	syscall.Mprotect(data[size:], syscall.PROT_NONE)
	for _, c := range crashes {
		if len(os.Args) > 1 && c.name == os.Args[1] {
			fmt.Println("printed before the crash")
			c.run()
			return
		}
	}
	fmt.Println(debug.SetPanicOnFault(true), debug.SetPanicOnFault(true))
	fault("write", func() { data[size] = 1 })
	fault("read", func() { fmt.Println(data[size+7]) })
	fault("copy", func() { copy(make([]byte, 2*size), data) })
	fault("string", func() { fmt.Println(unsafe.String(&data[size], 5)[2]) })
	fault("word", func() { fmt.Println(*(*uint64)(unsafe.Pointer(&data[size]))) })
	fault("low", func() { fmt.Println(*(*int)(unsafe.Pointer(uintptr(16)))) })
	fault("nil", func() { var p *big; p.last = 1 })
	fmt.Println(partial(make([]byte, 2*size), data) == size)
	sum, n := counted(data[size-10:])
	fmt.Println(sum > 0, n)
	fmt.Println(nested(3))
	done := make(chan bool)
	go func() {
		fmt.Println("another goroutine", debug.SetPanicOnFault(true))
		fault("other", func() { data[size+1] = 1 })
		done <- true
	}()
	<-done
	go func() { fmt.Println("a third", debug.SetPanicOnFault(false)); done <- true }()
	<-done
	for i := range 2000 {
		func() {
			defer func() { recover() }()
			data[size+i] = byte(len(make([]byte, 100)))
		}()
	}
	fmt.Println("done", debug.SetPanicOnFault(false))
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

func compares(a, b string) bool { return a == b }

func copies(to, from []byte) int { return copy(to, from) }

var crashes = []struct {
	name string
	run  func()
}{
	{"not asked", func() { data[size+1] = 1 }},
	{"not asked, under a recover", func() { fault("never", func() { data[size+1] = 1 }) }},
	{"not asked, in a goroutine", func() { go func() { data[size+1] = 1 }(); select {} }},
	{"asked in another goroutine", func() {
		done := make(chan bool)
		go func() { debug.SetPanicOnFault(true); done <- true }()
		<-done
		data[size+1] = 1
	}},
	{"asked, not recovered", func() { debug.SetPanicOnFault(true); data[size+1] = 1 }},
	{"asked, recovered, then another panic", func() {
		debug.SetPanicOnFault(true)
		fault("first", func() { data[size+1] = 1 })
		panic("second")
	}},
	{"not asked, comparing", func() { fmt.Println(compares(unsafe.String(&data[size], 300), strings.Repeat("a", 300))) }},
	{"not asked, copying", func() { fmt.Println(copies(make([]byte, 5000), data[size:])) }},
	{"asked, comparing, not recovered", func() {
		debug.SetPanicOnFault(true)
		fmt.Println(compares(unsafe.String(&data[size], 300), strings.Repeat("a", 300)))
	}},
	{"a low address", func() { fmt.Println(*(*int)(unsafe.Pointer(uintptr(16)))) }},
}

var (
	signal  = regexp.MustCompile(`\[signal SIG[A-Z]+: [a-z ]+ code=0x[0-9a-f]+ addr=0x[0-9a-f]+ pc=0x[0-9a-f]+\]`)
	address = regexp.MustCompile(`address 0x[0-9a-f]+`)
	frame   = regexp.MustCompile(`(?m)^(main\.[^(]*)\(.*\n.*/main\.go:([0-9]+)`)
)

func report(text string) string {
	first := frame.FindStringSubmatch(text)
	text, _, _ = strings.Cut(text, "\n\ngoroutine ")
	text = address.ReplaceAllString(signal.ReplaceAllString(text, "[the signal]"), "address")
	return strings.TrimSpace(text) + "\nin " + strings.Join(first[1:], " at line ")
}
