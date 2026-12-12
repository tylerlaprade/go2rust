// runtime.Caller, Callers and FuncForPC report Go's functions, files and
// lines, as log's Lshortfile does; a deferred call that a panic runs
// sees the panicking frames below it, and one that a return runs sees
// the function's end. They reported none.
package main

import (
	"fmt"
	"log"
	"os"
	"path/filepath"
	"runtime"
	"runtime/debug"
	"strings"
)

func where(skip int) string {
	pc, file, line, ok := runtime.Caller(skip + 1)
	if !ok {
		return "unknown"
	}
	return fmt.Sprintf("%s %s:%d", runtime.FuncForPC(pc).Name(), filepath.Base(file), line)
}

type counter struct{ n int }

func (c *counter) bump() string {
	c.n++
	return where(0)
}

func (c counter) peek() string {
	return where(0)
}

func generic[T any](v T) string {
	return where(0)
}

func callers() {
	pcs := make([]uintptr, 16)
	n := runtime.Callers(1, pcs)
	frames := runtime.CallersFrames(pcs[:n])
	for {
		f, more := frames.Next()
		if strings.HasPrefix(f.Function, "main.") {
			fmt.Println(" ", f.Function, filepath.Base(f.File), f.Line)
		}
		if !more {
			break
		}
	}
}

func panicky() {
	defer func() {
		fmt.Println("deferred in panic:", where(0), "|", where(1), "|", where(2))
		recover()
	}()
	panic("boom")
}

func returning() {
	defer func() {
		fmt.Println("deferred on return:", where(1))
	}()
	fmt.Println("returning")
}

func main() {
	fmt.Println(where(0))
	c := &counter{}
	fmt.Println(c.bump())
	fmt.Println(c.peek())
	fmt.Println(generic(1), "|", generic("s"))
	show := func() string { return where(0) + " <- " + where(1) }
	fmt.Println(show())
	fmt.Println("callers:")
	callers()
	panicky()
	returning()

	log.SetFlags(log.Lshortfile)
	log.SetOutput(os.Stdout)
	log.Println("logged")
	log.New(os.Stdout, "[x] ", log.Lshortfile).Printf("prefixed %d", 2)

	stack := string(debug.Stack())
	fmt.Println(strings.HasPrefix(stack, "goroutine 1 [running]:"), strings.Contains(stack, "main.main"))
}
