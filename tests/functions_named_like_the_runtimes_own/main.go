package main

import (
	"fmt"
	"path/filepath"
	"runtime"
)

func show(name string) {
	fmt.Println("==", name)
	pcs := make([]uintptr, 40)
	frames := runtime.CallersFrames(pcs[:runtime.Callers(2, pcs)])
	for {
		f, more := frames.Next()
		if f.Function != "" && f.Function != "runtime.goexit" && f.Function != "runtime.main" {
			fmt.Printf("  %s %s:%d\n", f.Function, filepath.Base(f.File), f.Line)
		}
		if !more {
			return
		}
	}
}

type thing struct{ n int }

func (t thing) method() { show("method value") }

func boom() { panic("boom") }

func main() {
	through_method(func() int { show("generic"); return 1 })
	plainly(func() { show("plain") })
	runner{"r"}.through_method(func() { show("a method of that name") })
	runner{"r"}.through_method(thing{1}.method)
	bound := runner{"r"}.through_method
	bound(func() { show("bound") })
	run_defers(func() { show("run_defers") })
	run_defers_panicking(func() { show("run_defers_panicking") }, 1)
	run_defers_exiting(func() { show("run_defers_exiting") })
	run_defers_at_return(func() { show("run_defers_at_return") })
	run_defers_other(func() { show("run_defers_other") })
	recovers("generic", func() { through_method(func() int { boom(); return 1 }) })
	recovers("defers", func() { run_defers(func() { boom() }) })
}
