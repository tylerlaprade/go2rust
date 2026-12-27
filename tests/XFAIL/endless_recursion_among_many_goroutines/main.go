package main

import (
	"bytes"
	"errors"
	"fmt"
	"os"
	"os/exec"
	"runtime"
	"strconv"
	"strings"
	"sync"
	"syscall"
	"time"
)

const (
	waiting      = 20000
	mostMemoryKB = 4 << 20
	mostTime     = time.Minute
)

func deep(n int) int {
	var pad [64]int
	pad[n%64] = n
	return deep(n+1) + pad[(n+1)%64]
}

func crash() {
	var started sync.WaitGroup
	for range waiting {
		started.Add(1)
		go func() {
			started.Done()
			select {}
		}()
	}
	started.Wait()
	fmt.Println(waiting, "goroutines wait")
	go deep(0)
	select {}
}

func memoryKB(pid int) int {
	if runtime.GOOS == "linux" {
		status, _ := os.ReadFile("/proc/" + strconv.Itoa(pid) + "/status")
		for line := range strings.Lines(string(status)) {
			if kb, found := strings.CutPrefix(line, "VmRSS:"); found {
				n, _ := strconv.Atoi(strings.Fields(kb)[0])
				return n
			}
		}
		return 0
	}
	out, _ := exec.Command("ps", "-o", "rss=", "-p", strconv.Itoa(pid)).Output()
	n, _ := strconv.Atoi(strings.TrimSpace(string(out)))
	return n
}

func watch(pid int, ended chan struct{}) string {
	start := time.Now()
	for {
		select {
		case <-ended:
			return ""
		case <-time.After(50 * time.Millisecond):
		}
		if kb := memoryKB(pid); kb > mostMemoryKB {
			syscall.Kill(pid, syscall.SIGKILL)
			return "stopped for using too much memory"
		}
		if time.Since(start) > mostTime {
			syscall.Kill(pid, syscall.SIGKILL)
			return "stopped for taking too long"
		}
	}
}

func system() string {
	release, _ := exec.Command("uname", "-sr").Output()
	limit, _ := os.ReadFile("/proc/sys/vm/max_map_count")
	return strings.TrimSpace(string(release)) + ", vm.max_map_count " + strings.TrimSpace(string(limit))
}

func main() {
	if os.Getenv("CI") == "" {
		fmt.Println("This starts", waiting, "goroutines, so it runs only on GitHub, where CI is set.")
		os.Exit(1)
	}
	if len(os.Args) > 1 {
		crash()
	}
	var out, errs bytes.Buffer
	cmd := exec.Command(os.Args[0], "crash")
	cmd.Stdout, cmd.Stderr = &out, &errs
	if err := cmd.Start(); err != nil {
		panic(err)
	}
	ended, said := make(chan struct{}), make(chan string)
	go func() { said <- watch(cmd.Process.Pid, ended) }()
	err := cmd.Wait()
	close(ended)
	fmt.Print(out.String())
	if stopped := <-said; stopped != "" {
		fmt.Println(stopped)
	}
	report := errs.String()
	if exit, ok := errors.AsType[*exec.ExitError](err); !ok || exit.ExitCode() != 2 || !strings.Contains(report, "fatal error: stack overflow") {
		fmt.Println("no stack overflow reported on", system())
	}
	fmt.Println(err)
	for line := range strings.Lines(report) {
		if strings.HasPrefix(line, "fatal error:") {
			fmt.Print(line)
		}
	}
}
