package main

import (
	"bufio"
	"errors"
	"fmt"
	"io"
	"os"
	"os/exec"
	"runtime/debug"
	"strconv"
	"strings"
	"sync"
	"sync/atomic"
	"time"
)

const (
	together      = 2
	apart         = 16
	limit         = 1 << 26
	morePipeHolds = 1 << 20
	longest       = 25 * time.Second
	untilBothFail = 200 * time.Millisecond
	met           = "met"
)

var arrived atomic.Int32

func deeper(n, meetAt int) int {
	var a [512]int
	a[n%512] = n
	if n%apart == 0 {
		if meetAt == 0 {
			fmt.Println(n)
		} else if n == meetAt {
			if arrived.Add(1) == together {
				fmt.Println(met)
			}
			for arrived.Load() < together {
			}
		}
	}
	return deeper(n+1, meetAt) + a[(n+1)%512]
}

func overflowAlone() {
	go func() { fmt.Println(deeper(0, 0)) }()
	select {}
}

func overflowTogether(meetAt int) {
	go os.Stderr.Write(make([]byte, morePipeHolds))
	for range together {
		go func() { fmt.Println(deeper(0, meetAt)) }()
	}
	select {}
}

func overflow(args ...string) (last, end string) {
	report, stderr, err := os.Pipe()
	if err != nil {
		panic(err)
	}
	cmd := exec.Command(os.Args[0], args...)
	cmd.Stderr = stderr
	stdout, err := cmd.StdoutPipe()
	if err != nil {
		panic(err)
	}
	if err := cmd.Start(); err != nil {
		panic(err)
	}
	stderr.Close()
	late := time.AfterFunc(longest, func() { cmd.Process.Kill() })
	defer late.Stop()
	said := make(chan string, 1)
	read := sync.OnceFunc(func() {
		go func() {
			text, err := io.ReadAll(report)
			if err != nil {
				panic(err)
			}
			said <- string(text)
		}()
	})
	if args[0] == "alone" {
		read()
	}
	lines := bufio.NewScanner(stdout)
	for lines.Scan() {
		last = lines.Text()
		if last == met {
			time.Sleep(untilBothFail)
			break
		}
	}
	read()
	text := strings.ReplaceAll(<-said, "\x00", "")
	end = "exit 0"
	if err := cmd.Wait(); err != nil {
		var exit *exec.ExitError
		if !errors.As(err, &exit) {
			panic(err)
		}
		end = exit.Error()
	}
	for _, part := range []string{
		fmt.Sprintf("runtime: goroutine stack exceeds %d-byte limit\n", limit),
		"fatal error: ",
		"stack overflow",
	} {
		if !strings.Contains(text, part) {
			end += fmt.Sprintf(", without %q", part)
		}
	}
	for _, wrong := range []string{"SIGSEGV", "SIGBUS", "unexpected fault"} {
		if strings.Contains(text, wrong) {
			end += ", with " + wrong
		}
	}
	return last, end
}

func main() {
	debug.SetMaxStack(limit)
	if len(os.Args) == 1 {
		deepest, end := overflow("alone")
		fmt.Println("alone:", end)
		last, end := overflow("together", deepest)
		fmt.Printf("%s: %s\n", last, end)
	} else if os.Args[1] == "alone" {
		overflowAlone()
	} else if deepest, err := strconv.Atoi(os.Args[2]); err != nil {
		panic(err)
	} else {
		overflowTogether(deepest - apart)
	}
}
