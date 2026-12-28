package main

import (
	"bytes"
	"errors"
	"fmt"
	"math"
	"os"
	"os/exec"
	"runtime"
	"runtime/debug"
	"sync"
	"time"
)

const longest = 20 * time.Second

func lockThreads(n int) (release func()) {
	hold := make(chan struct{})
	var locked, done sync.WaitGroup
	for range n {
		locked.Add(1)
		done.Go(func() {
			runtime.LockOSThread()
			defer runtime.UnlockOSThread()
			locked.Done()
			<-hold
		})
	}
	locked.Wait()
	return func() { close(hold); done.Wait() }
}

var children = []struct {
	name string
	run  func()
}{
	{"more locked than allowed", func() {
		debug.SetMaxThreads(60)
		lockThreads(400)
	}},
	{"in a goroutine that recovers", func() {
		debug.SetMaxThreads(60)
		go func() {
			defer func() { fmt.Println("recovered", recover()) }()
			lockThreads(400)
		}()
		select {}
	}},
	{"a limit already passed", func() {
		lockThreads(100)
		debug.SetMaxThreads(50)
	}},
	{"none allowed", func() { debug.SetMaxThreads(0) }},
	{"fewer than none allowed", func() { debug.SetMaxThreads(-7) }},
	{"fewer locked than allowed", func() {
		debug.SetMaxThreads(400)
		lockThreads(100)()
	}},
	{"more goroutines than threads allowed", func() {
		runtime.GOMAXPROCS(4)
		debug.SetMaxThreads(60)
		var done sync.WaitGroup
		for range 2000 {
			done.Go(func() { time.Sleep(time.Millisecond) })
		}
		done.Wait()
	}},
}

func ending(name string) string {
	var out, errs bytes.Buffer
	cmd := exec.Command(os.Args[0], name)
	cmd.Stdout, cmd.Stderr = &out, &errs
	late := time.AfterFunc(longest, func() { cmd.Process.Kill() })
	defer late.Stop()
	status := 0
	if err := cmd.Run(); err != nil {
		exit, ok := errors.AsType[*exec.ExitError](err)
		if !ok {
			return err.Error()
		}
		status = exit.ExitCode()
	}
	report := bytes.SplitN(errs.Bytes(), []byte("\n"), 3)
	return fmt.Sprintf("status %d, %q, %q", status, out.String(), report[:min(len(report), 2)])
}

func main() {
	for _, c := range children {
		if len(os.Args) == 1 {
			fmt.Printf("%s: %s\n", c.name, ending(c.name))
		} else if c.name == os.Args[1] {
			c.run()
			fmt.Println("went on")
		}
	}
	if len(os.Args) == 1 {
		fmt.Println(debug.SetMaxThreads(math.MaxInt64), debug.SetMaxThreads(5000), debug.SetMaxThreads(10000))
	}
}
