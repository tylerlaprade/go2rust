package main

import (
	"bytes"
	"errors"
	"fmt"
	"os"
	"os/exec"
	"runtime"
	"strings"
	"sync"
	"syscall"
	"time"
)

const (
	mostProcessesOnLinux = 6
	threads              = 9000
	longest              = 25 * time.Second
)

func limitThreads() {
	if runtime.GOOS != "linux" {
		return
	}
	if err := syscall.Setrlimit(mostProcessesOnLinux, &syscall.Rlimit{Cur: 1, Max: 1}); err != nil {
		panic(err)
	}
}

func lockThreads() {
	var locked sync.WaitGroup
	for range threads {
		locked.Add(1)
		go func() {
			runtime.LockOSThread()
			locked.Done()
			select {}
		}()
	}
	locked.Wait()
}

func fromMain() {
	limitThreads()
	lockThreads()
	fmt.Println("every thread started")
}

func fromAnotherGoroutine() {
	limitThreads()
	go func() {
		defer func() { fmt.Println("recovered", recover()) }()
		lockThreads()
		fmt.Println("every thread started")
	}()
	select {}
}

func whileCollecting() {
	go func() {
		for {
			runtime.GC()
		}
	}()
	fromAnotherGoroutine()
}

var children = []struct {
	name string
	run  func()
}{
	{"main", fromMain},
	{"another goroutine", fromAnotherGoroutine},
	{"another goroutine while the collector runs", whileCollecting},
}

func statusOfThisSystem() int {
	if runtime.GOOS == "darwin" {
		return 1
	}
	return 2
}

func ending(name string) string {
	var out, errs bytes.Buffer
	cmd := exec.Command(os.Args[0], name)
	cmd.Stdout, cmd.Stderr = &out, &errs
	late := time.AfterFunc(longest, func() { cmd.Process.Kill() })
	defer late.Stop()
	err := cmd.Run()
	first, _, _ := strings.Cut(errs.String(), "\n")
	first, _, _ = strings.Cut(first, " (have ")
	said := fmt.Sprintf("%s%q", out.String(), first)
	exit, ok := errors.AsType[*exec.ExitError](err)
	if !ok || exit.ExitCode() != statusOfThisSystem() {
		return fmt.Sprint(said, " ", err)
	}
	return said + " and the status Go ends with"
}

func main() {
	if os.Getenv("CI") == "" {
		fmt.Println("This starts threads until the system refuses, so it runs only on GitHub, where CI is set.")
		os.Exit(1)
	}
	if os.Getuid() == 0 {
		fmt.Println("Linux doesn't limit root's threads, so this needs another user.")
		os.Exit(1)
	}
	for _, c := range children {
		if len(os.Args) == 1 {
			fmt.Printf("%s: %s\n", c.name, ending(c.name))
		} else if c.name == os.Args[1] {
			c.run()
		}
	}
}
