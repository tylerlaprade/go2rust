package main

import (
	"fmt"
	"path/filepath"
	"runtime"
	"runtime/debug"
	"strings"
	"sync"
)

var sources = filepath.ToSlash(runtime.GOROOT()) + "/src/"

func inGo(path string) string {
	if name, found := strings.CutPrefix(path, sources); found {
		return name
	}
	return "another file: " + path
}

func report(stack string) {
	for line := range strings.Lines(stack) {
		if path, found := strings.CutPrefix(line, "\t"); found && strings.Contains(path, "src") && !strings.Contains(path, "main.go") {
			path, _, _ = strings.Cut(path, ".go:")
			fmt.Println(" ", inGo(path+".go"))
		}
	}
}

func main() {
	func() {
		defer func() {
			recover()
			callers := make([]uintptr, 32)
			frames := runtime.CallersFrames(callers[:runtime.Callers(1, callers)])
			for {
				frame, more := frames.Next()
				if strings.HasPrefix(frame.Function, "runtime.") {
					fmt.Println(frame.Function, strings.ReplaceAll(inGo(frame.File), runtime.GOARCH, "GOARCH"))
				}
				if !more {
					break
				}
			}
			report(string(debug.Stack()))
		}()
		panic("somewhere")
	}()
	var wait sync.WaitGroup
	wait.Go(func() { report(string(debug.Stack())) })
	wait.Wait()
	_, file, _, _ := runtime.Caller(0)
	fmt.Println(strings.HasSuffix(file, "/main.go"), strings.Contains(file, `\`))
}
