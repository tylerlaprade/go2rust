package main

import (
	"fmt"
	"os"
	"os/exec"
	"strings"

	"go2rust/tests/XFAIL/windows_libraries_fault/system"
)

var functions = []string{"strlen", "memcmp", "RtlFillMemory", system.Nowhere}

func crash(name string) {
	system.ReadsWritesOrRuns(name)
	fmt.Println(name, "came back")
}

func child(name, where string) {
	exe, err := os.Executable()
	if err != nil {
		panic(err)
	}
	report, err := exec.Command(exe, name, where).CombinedOutput()
	text := system.AsOnWindows(string(report), err, name, where)
	fmt.Println(name, "in", where)
	for line := range strings.Lines(text) {
		switch {
		case strings.HasPrefix(line, "Exception "), strings.HasPrefix(line, "exit "):
			fields := strings.Fields(line)
			fmt.Println(" ", strings.Join(fields[:len(fields)-1], " "))
		case strings.HasPrefix(line, "main."), strings.HasPrefix(line, "go2rust: "):
			before, _, _ := strings.Cut(line, "(")
			fmt.Println(" ", strings.TrimSpace(before))
		case strings.HasPrefix(line, "created by main."):
			creator, _, _ := strings.Cut(line, " in goroutine")
			fmt.Println(" ", creator)
			return
		}
	}
}

func main() {
	if len(os.Args) == 1 {
		for _, name := range functions {
			child(name, "main")
			child(name, "a goroutine")
		}
		return
	}
	if os.Args[2] == "main" {
		crash(os.Args[1])
		return
	}
	done := make(chan bool)
	go func() {
		defer close(done)
		crash(os.Args[1])
	}()
	<-done
}
