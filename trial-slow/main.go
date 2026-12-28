package main

import (
	"bytes"
	"fmt"
	"iter"
	"os"
	"os/exec"
	"regexp"
	"runtime"
	"runtime/debug"
	"strings"
	"sync"
	"time"

	"go2rust/tests/XFAIL/locked_goroutines_stay_put/threads"
)

var (
	atStart     = threads.ID()
	headAtStart = head()
)

func head() string {
	first, _, _ := strings.Cut(string(debug.Stack()), "\n")
	_, state, _ := strings.Cut(first, "[")
	return "[" + state
}

func busy(n int) (stop func() map[uintptr]bool) {
	var (
		wait sync.WaitGroup
		mu   sync.Mutex
		done = make(chan bool)
		seen = map[uintptr]bool{}
	)
	for range n {
		wait.Go(func() {
			for {
				select {
				case <-done:
					return
				default:
				}
				id := threads.ID()
				mu.Lock()
				seen[id] = true
				mu.Unlock()
				runtime.Gosched()
			}
		})
	}
	return func() map[uintptr]bool {
		close(done)
		wait.Wait()
		return seen
	}
}

func staysOnItsThread() (moved int) {
	stop := busy(8)
	type result struct {
		id    uintptr
		moved int
	}
	results := make(chan result)
	for i := range 4 {
		go func() {
			runtime.LockOSThread()
			r := result{id: threads.ID()}
			there, back := make(chan int), make(chan int)
			go func() {
				for n := range there {
					back <- n
				}
			}()
			var mu sync.Mutex
			for n := range 400 {
				switch (n + i) % 5 {
				case 0:
					time.Sleep(10 * time.Microsecond)
				case 1:
					there <- n
					<-back
				case 2:
					runtime.Gosched()
				case 3:
					mu.Lock()
					go mu.Unlock()
					mu.Lock()
					mu.Unlock()
				case 4:
					select {
					case <-time.After(time.Microsecond):
					case <-back:
					}
				}
				if threads.ID() != r.id {
					r.moved++
				}
			}
			close(there)
			results <- r
		}()
	}
	for range 4 {
		moved += (<-results).moved
	}
	stop()
	return moved
}

func staysOnItsThreadAmongFew() {
	defer runtime.GOMAXPROCS(runtime.GOMAXPROCS(0))
	for _, n := range []int{1, 2, 4} {
		runtime.GOMAXPROCS(n)
		moved := 0
		for range 20 {
			moved += staysOnItsThread()
			stamp("among", n)
		}
		fmt.Println("moved", moved, "times with", n)
	}
}

func sharesItsThreadWithNone() {
	stop := busy(8)
	ids := make(chan uintptr)
	hold := make(chan bool)
	for range 4 {
		go func() {
			runtime.LockOSThread()
			for range 200 {
				time.Sleep(10 * time.Microsecond)
			}
			ids <- threads.ID()
			<-hold
		}()
	}
	mine := map[uintptr]bool{}
	for range 4 {
		mine[<-ids] = true
	}
	stop()
	stop = busy(20)
	time.Sleep(20 * time.Millisecond)
	shared := 0
	for id := range stop() {
		if mine[id] {
			shared++
		}
	}
	close(hold)
	fmt.Println("locked threads:", len(mine), "shared:", shared)
}

func leavesNoThread() {
	left := make(chan uintptr)
	for i := range 20 {
		go func() {
			runtime.LockOSThread()
			defer func() { left <- threads.ID() }()
			if i%2 == 0 {
				runtime.Goexit()
			}
		}()
	}
	ids := map[uintptr]bool{}
	for range 20 {
		ids[<-left] = true
	}
	fmt.Println("threads left locked:", len(ids))
	time.Sleep(50 * time.Millisecond)
	stop := busy(20)
	time.Sleep(50 * time.Millisecond)
	again := 0
	for id := range stop() {
		if ids[id] && runtime.GOOS != "linux" {
			again++
		}
	}
	fmt.Println("used again:", again)
}

func leavesNothingToNewThreads() {
	done := make(chan bool)
	go func() {
		defer close(done)
		runtime.LockOSThread()
		threads.SetName("only this one")
		var wait sync.WaitGroup
		wrong := make(chan string, 64)
		for range 64 {
			wait.Go(func() {
				runtime.LockOSThread()
				time.Sleep(time.Millisecond)
				if threads.Name() == "only this one" {
					wrong <- "took the name"
				}
			})
		}
		wait.Wait()
		fmt.Println("threads with its name:", len(wrong))
	}()
	<-done
}

func counts() {
	fmt.Println("unlocked", head())
	runtime.UnlockOSThread()
	runtime.LockOSThread()
	fmt.Println("locked", head())
	runtime.LockOSThread()
	runtime.UnlockOSThread()
	fmt.Println("locked twice and unlocked", head())
	next, stop := iter.Pull(func(yield func(string) bool) {
		id := threads.ID()
		for yield(head()) {
			time.Sleep(time.Microsecond)
			if threads.ID() != id {
				fmt.Println("the sequence moved")
			}
		}
	})
	for range 3 {
		text, _ := next()
		fmt.Println("in a sequence", text)
	}
	stop()
	fmt.Println("after it", head())
	done := make(chan string)
	go func() { done <- head() }()
	fmt.Println("a goroutine it started", <-done)
	runtime.UnlockOSThread()
	fmt.Println("unlocked again", head())
}

func oneAtATime() {
	defer runtime.GOMAXPROCS(runtime.GOMAXPROCS(1))
	total := 0
	turn := []chan bool{make(chan bool), make(chan bool), make(chan bool)}
	done := make(chan bool)
	for i, mine := range turn {
		go func() {
			if i != 1 {
				runtime.LockOSThread()
			}
			for range 2000 {
				<-mine
				total += i
				turn[(i+1)%len(turn)] <- true
			}
			if i == 0 {
				<-mine
			}
			done <- true
		}()
	}
	turn[0] <- true
	for range turn {
		<-done
	}
	fmt.Println("in turns", total)
}

func pull(before, inside, between func(), n int) {
	before()
	next, _ := iter.Pull(func(yield func(int) bool) {
		inside()
		yield(1)
	})
	next()
	between()
	for range n {
		next()
	}
	fmt.Println("goes on")
}

func nothing() {}

var children = []struct {
	name string
	run  func()
}{
	{"locks inside", func() { pull(nothing, runtime.LockOSThread, nothing, 1) }},
	{"unlocks inside", func() { pull(runtime.LockOSThread, runtime.UnlockOSThread, nothing, 1) }},
	{"locks after", func() { pull(nothing, nothing, runtime.LockOSThread, 1) }},
	{"unlocks after", func() { pull(runtime.LockOSThread, nothing, runtime.UnlockOSThread, 1) }},
	{"locks again after", func() { pull(runtime.LockOSThread, nothing, runtime.LockOSThread, 1) }},
	{"locks and unlocks after", func() {
		pull(nothing, nothing, func() { runtime.LockOSThread(); runtime.UnlockOSThread() }, 1)
	}},
	{"locks inside and returns", func() {
		next, _ := iter.Pull(func(func(int) bool) { runtime.LockOSThread() })
		next()
		fmt.Println("goes on")
	}},
	{"resumes on another locked thread", func() {
		runtime.LockOSThread()
		next, _ := iter.Pull(func(yield func(int) bool) { yield(1); yield(2) })
		next()
		done := make(chan bool)
		go func() {
			runtime.LockOSThread()
			next()
			close(done)
		}()
		<-done
		fmt.Println("goes on")
	}},
	{"panics", func() {
		runtime.LockOSThread()
		panic("locked")
	}},
	{"main leaves its thread", func() {
		runtime.LockOSThread()
		id := threads.ID()
		for range 4 {
			go func() {
				time.Sleep(20 * time.Millisecond)
				if threads.ID() == id {
					fmt.Println("on main's thread")
				}
			}()
		}
		go func() {
			time.Sleep(60 * time.Millisecond)
			fmt.Println("the others go on")
			os.Exit(3)
		}()
		runtime.Goexit()
	}},
	{"main leaves its thread to nothing", func() {
		runtime.LockOSThread()
		runtime.Goexit()
	}},
	{"locked in init", func() {
		stop := busy(8)
		moved := false
		for range 200 {
			time.Sleep(10 * time.Microsecond)
			moved = moved || threads.ID() != atStart
		}
		seen := stop()
		fmt.Println("main moved:", moved, "shared:", seen[atStart], head())
	}},
	{"goexit in init", nothing},
	{"panics in init", nothing},
}

var began = time.Now()

func stamp(what string, n int) { println("STAMP", time.Since(began).Milliseconds(), what, n) }

var addresses = regexp.MustCompile(`0x[0-9a-f]+`)

func child(name string) {
	exe, err := os.Executable()
	if err != nil {
		panic(err)
	}
	c := exec.Command(exe, name)
	var out, errs bytes.Buffer
	c.Stdout, c.Stderr = &out, &errs
	err = c.Run()
	fmt.Printf("%s: %v\n%s", name, err, out.String())
	for line := range strings.Lines(addresses.ReplaceAllString(errs.String(), "0x?")) {
		if strings.TrimSpace(line) == "" {
			break
		}
		fmt.Print("  ", line)
	}
	for line := range strings.Lines(errs.String()) {
		if strings.HasPrefix(line, "goroutine 1 [running") {
			fmt.Print("  ", line)
		}
	}
}

func init() {
	if len(os.Args) == 1 {
		return
	}
	switch os.Args[1] {
	case "locked in init":
		runtime.LockOSThread()
	case "goexit in init":
		go func() {
			time.Sleep(20 * time.Millisecond)
			fmt.Println("the others go on")
			os.Exit(4)
		}()
		runtime.Goexit()
	case "panics in init":
		panic("in init")
	}
}

func main() {
	if len(os.Args) > 1 {
		for _, c := range children {
			if c.name == os.Args[1] {
				c.run()
			}
		}
		return
	}
	fmt.Println("at start", headAtStart, threads.IsMain() || threads.ID() != atStart)
	counts()
	stamp("counts", 0)
	fmt.Println("moved", staysOnItsThread(), "times")
	staysOnItsThreadAmongFew()
	stamp("staysOnItsThreadAmongFew", 0)
	sharesItsThreadWithNone()
	stamp("sharesItsThreadWithNone", 0)
	leavesNoThread()
	stamp("leavesNoThread", 0)
	leavesNothingToNewThreads()
	stamp("leavesNothingToNewThreads", 0)
	oneAtATime()
	stamp("oneAtATime", 0)
	for _, c := range children {
		child(c.name)
		stamp(c.name, 0)
	}
}
