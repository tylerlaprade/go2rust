package main

import (
	"fmt"
	"os"
	"os/exec"
	"runtime"
	"runtime/debug"
	"strings"
	"sync"
	"test/refuse"
	"time"
)

func lockThreads(n int) {
	var locked sync.WaitGroup
	for range n {
		locked.Add(1)
		go func() {
			runtime.LockOSThread()
			locked.Done()
			time.Sleep(time.Hour)
		}()
	}
	locked.Wait()
	fmt.Println("all locked")
}

func run(mode string) string {
	self, err := os.Executable()
	if err != nil {
		panic(err)
	}
	out, err := exec.Command(self, mode).CombinedOutput()
	fmt.Println(mode, err)
	return string(out)
}

func ending(mode string) {
	said := map[string]bool{}
	for line := range strings.Lines(run(mode)) {
		text, _, _ := strings.Cut(strings.TrimSpace(line), " (have")
		for _, start := range []string{"runtime: program", "runtime: failed", "runtime: may", "fatal error: ", "all locked", "limit"} {
			if strings.HasPrefix(text, start) && !said[text] {
				said[text] = true
				fmt.Println(" ", text)
			}
		}
	}
}

func main() {
	if len(os.Args) > 1 {
		switch os.Args[1] {
		case "under the limit":
			lockThreads(100)
			fmt.Println("limit", debug.SetMaxThreads(1000), debug.SetMaxThreads(2000))
		case "over the limit":
			debug.SetMaxThreads(60)
			lockThreads(400)
		case "lowered under the threads there are":
			lockThreads(100)
			debug.SetMaxThreads(50)
			fmt.Println("limit was lowered")
		case refuse.Mode:
			runtime.GOMAXPROCS(1)
			refuse.Threads()
			lockThreads(400)
		case refuse.AtOnce:
			refuse.Threads()
			lockThreads(400)
		}
		return
	}
	ending("under the limit")
	ending("over the limit")
	ending("lowered under the threads there are")
	if refuse.Possible() {
		ending(refuse.Mode)
		run(refuse.AtOnce)
	} else {
		fmt.Print(refuse.Report)
	}
}
