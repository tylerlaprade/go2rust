package main

import (
	"bytes"
	"errors"
	"fmt"
	"os"
	"os/exec"
	"os/signal"
	"runtime"
	"runtime/debug"
	"strings"
	"sync"
	"syscall"
	"time"
)

const size = 1 << 16

var closed []byte

func deeper(n int) int {
	var a [64]int
	a[n%64] = n
	return deeper(n+1) + a[(n+1)%64] + a[n*7%64]
}

func overflow() {
	debug.SetMaxStack(1 << 22)
	go func() { fmt.Println(deeper(0)) }()
	select {}
}

func fault() {
	defer func() { fmt.Println("recovered", recover() != nil) }()
	fmt.Println(closed[7])
}

func asked() {
	defer debug.SetPanicOnFault(debug.SetPanicOnFault(true))
	fault()
}

func send(s syscall.Signal) {
	defer func() {
		if recover() != nil {
			fmt.Println("recovered from a sent signal")
		}
	}()
	debug.SetPanicOnFault(true)
	syscall.Kill(syscall.Getpid(), s)
	for t := time.Now(); time.Since(t) < 200*time.Millisecond; {
	}
	debug.SetPanicOnFault(false)
}

func received(c chan os.Signal, sent syscall.Signal) {
	n := 0
	for len(c) > 0 {
		if <-c == sent {
			n++
		}
	}
	fmt.Println("received", n)
}

var both = []os.Signal{syscall.SIGSEGV, syscall.SIGBUS}

var others = func() (all []os.Signal) {
	for s := syscall.Signal(1); s < 65; s++ {
		if s != syscall.SIGCHLD {
			all = append(all, s)
		}
	}
	return
}()

var told = []struct {
	name string
	tell func(c chan os.Signal)
}{
	{"nothing", func(c chan os.Signal) {}},
	{"notify", func(c chan os.Signal) { signal.Notify(c, both...) }},
	{"notify all", func(c chan os.Signal) { signal.Notify(c) }},
	{"ignore", func(c chan os.Signal) { signal.Ignore(both...) }},
	{"notify, reset", func(c chan os.Signal) { signal.Notify(c); signal.Reset() }},
	{"notify, stop", func(c chan os.Signal) { signal.Notify(c); signal.Stop(c) }},
	{"ignore, notify", func(c chan os.Signal) { signal.Ignore(both...); signal.Notify(c, both...) }},
	{"notify, ignore", func(c chan os.Signal) { signal.Notify(c, both...); signal.Ignore(both...) }},
	{"ignore all but SIGCHLD", func(chan os.Signal) { signal.Ignore(others...) }},
	{"ignore, reset", func(c chan os.Signal) { signal.Ignore(both...); signal.Reset(both...) }},
}

var done = []struct {
	name   string
	atOnce int
	do     func(c chan os.Signal)
}{
	{"overflow", 4, func(chan os.Signal) { overflow() }},
	{"fault", 4, func(chan os.Signal) { asked(); asked(); fault() }},
	{"nil", 4, func(chan os.Signal) { var p *int; fmt.Println(*p) }},
	{"sent SIGSEGV", 4, func(c chan os.Signal) { send(syscall.SIGSEGV); received(c, syscall.SIGSEGV) }},
	{"sent SIGBUS", 4, func(c chan os.Signal) { send(syscall.SIGBUS); received(c, syscall.SIGBUS) }},
	{"collections", 4, func(chan os.Signal) { collect(); fmt.Println("collected") }},
	{"a child", 4, func(chan os.Signal) {
		out, err := exec.Command("/bin/sh", "-c", "kill -SEGV $$; echo survived").Output()
		fmt.Print(string(out), strings.TrimSuffix(err.Error(), " (core dumped)"), "\n")
	}},
}

func collect() {
	stop := make(chan bool)
	for range 4 {
		go func() {
			for {
				select {
				case <-stop:
					return
				default:
					_ = append(make([]byte, 1000+len(stop)), 1)
				}
			}
		}()
	}
	for range 20 {
		runtime.GC()
	}
	close(stop)
}

const power, processorTime = syscall.Signal(30), syscall.Signal(24)

func unasked() {
	collected := make(chan bool)
	go func() { collect(); collected <- true }()
	sent := 0
	for done := false; !done || sent < 300; sent++ {
		syscall.Kill(syscall.Getpid(), power)
		syscall.Kill(syscall.Getpid(), processorTime)
		exec.Command("/bin/kill", "-s", "XCPU", fmt.Sprint(syscall.Getpid())).Run()
		select {
		case <-collected:
			done = true
		default:
		}
	}
	fmt.Println("goes on")
}

func crowded() {
	c := make(chan os.Signal, 1000)
	signal.Notify(c, syscall.SIGSEGV, power, processorTime)
	finished := make(chan int)
	for range 4 {
		go func() {
			debug.SetPanicOnFault(true)
			caught := 0
			var kept [][]byte
			for i := range 3000 {
				func() {
					defer func() {
						if recover() != nil {
							caught++
						}
					}()
					if len(kept) == 500 {
						kept = nil
					}
					kept = append(kept, make([]byte, 100+i%1000))
					kept[len(kept)-1][0] = closed[i]
				}()
			}
			finished <- caught
		}()
	}
	for range 300 {
		syscall.Kill(syscall.Getpid(), syscall.SIGSEGV)
		syscall.Kill(syscall.Getpid(), power)
		syscall.Kill(syscall.Getpid(), processorTime)
		runtime.Gosched()
	}
	for range 4 {
		fmt.Println("recovered", <-finished)
	}
	received := map[os.Signal]bool{}
	for len(received) < 3 {
		received[<-c] = true
	}
	fmt.Println("received all three")
}

func ignored(when string) {
	fmt.Println(when, signal.Ignored(syscall.SIGSEGV), signal.Ignored(syscall.SIGBUS))
}

func run(cmd *exec.Cmd) string {
	var out, errs bytes.Buffer
	cmd.Stdout, cmd.Stderr = &out, &errs
	limit, _ := time.ParseDuration(os.Getenv("LATE"))
	fired, began := false, time.Now()
	late := time.AfterFunc(limit, func() { fired = true; cmd.Process.Kill() })
	defer late.Stop()
	end := "exit 0"
	if exit, ok := errors.AsType[*exec.ExitError](cmd.Run()); ok {
		end = strings.TrimSuffix(exit.String(), " (core dumped)")
	}
	if f, err := os.OpenFile(os.Getenv("LOG"), os.O_APPEND|os.O_CREATE|os.O_WRONLY, 0o644); err == nil {
		use := cmd.ProcessState.SysUsage().(*syscall.Rusage)
		fmt.Fprintf(f, "%q\t%.1f\t%v\t%s\t%d MB\t%.1f system s\t%.300q\t%.900q\n", cmd.Args[1:], time.Since(began).Seconds(), fired, end, use.Maxrss>>20, float64(use.Stime.Sec)+float64(use.Stime.Usec)/1e6, out.String(), errs.String())
		f.Close()
	}
	first, rest, _ := strings.Cut(errs.String(), "\n")
	if strings.HasPrefix(first, "unexpected fault address") {
		first, _, _ = strings.Cut(rest, "\n")
	}
	return strings.TrimSpace(out.String() + first + "\n" + end)
}

func sideBySide(atOnce int, cmds []*exec.Cmd) []string {
	got := make([]string, len(cmds))
	free := make(chan bool, atOnce)
	var all sync.WaitGroup
	for i, cmd := range cmds {
		free <- true
		all.Go(func() {
			got[i] = run(cmd)
			<-free
		})
	}
	all.Wait()
	return got
}

func main() {
	closed, _ = syscall.Mmap(-1, 0, size, syscall.PROT_NONE, syscall.MAP_ANON|syscall.MAP_PRIVATE)
	if len(os.Args) == 2 {
		if os.Args[1] == "unasked" {
			unasked()
			return
		}
		crowded()
		return
	}
	if len(os.Args) == 3 {
		c := make(chan os.Signal, 1000)
		for _, t := range told {
			if t.name == os.Args[1] {
				t.tell(c)
			}
		}
		for _, d := range done {
			if d.name == os.Args[2] {
				d.do(c)
			}
		}
		return
	}
	ignored("at the start")
	signal.Ignore(syscall.SIGSEGV)
	ignored("after Ignore")
	signal.Reset(syscall.SIGSEGV)
	ignored("after Reset")
	signal.Notify(make(chan os.Signal, 1), syscall.SIGSEGV)
	ignored("after Notify")
	signal.Reset()

	reaches := runtime.GOOS == "linux"
	var results []string
	for _, d := range done {
		var cmds []*exec.Cmd
		for _, t := range told {
			cmds = append(cmds, exec.Command(os.Args[0], t.name, d.name))
		}
		results = append(results, sideBySide(d.atOnce, cmds)...)
	}
	for i, d := range done {
		for j, t := range told {
			got := results[i*len(told)+j]
			if name, sent := strings.CutPrefix(d.name, "sent "); sent {
				want := map[string]string{"SIGSEGV": "SIGSEGV: segmentation violation", "SIGBUS": "SIGBUS: bus error"}[name] + "\nexit status 2"
				switch {
				case reaches && strings.HasSuffix(t.name, "notify") || reaches && t.name == "notify all":
					want = "received 1\n\nexit 0"
				case reaches && strings.HasPrefix(t.name, "ignore") || reaches && strings.HasSuffix(t.name, "ignore"):
					want = "received 0\n\nexit 0"
				}
				if got == want {
					got = "as Go does"
				}
			}
			fmt.Printf("== %s after %s\n%s\n", d.name, t.name, got)
		}
	}
	started := exec.Command("/bin/sh", "-c", `trap "" SEGV BUS; exec "$0" nothing "sent SIGSEGV"`, os.Args[0])
	fmt.Printf("== started with the signals ignored\n%s\n", run(started))
	if reaches {
		results := sideBySide(2, []*exec.Cmd{exec.Command(os.Args[0], "crowded"), exec.Command(os.Args[0], "unasked")})
		if got := results[0]; got != "recovered 3000\nrecovered 3000\nrecovered 3000\nrecovered 3000\nreceived all three\n\nexit 0" {
			fmt.Println(got)
		}
		if got := results[1]; got != "goes on\n\nexit 0" {
			fmt.Println(got)
		}
	}
}
