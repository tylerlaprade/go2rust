// runtime.Goexit in the main goroutine: the program runs on without main
// until no goroutine is left, or none can run, and then ends with status
// 2. Goexit runs the deferred calls, and goes on when one of them panics
// and a later one recovers. The program runs itself once for each case and
// prints how that run ended.
package main

import (
	"context"
	"errors"
	"fmt"
	"iter"
	"os"
	"os/exec"
	"os/signal"
	"runtime"
	"strconv"
	"strings"
	"sync"
	"time"
)

type level int

func exitThenRecovered() {
	defer fmt.Println("first defer")
	defer func() { fmt.Println("recovered", recover()) }()
	defer func() { panic("in defer") }()
	runtime.Goexit()
}

func panicThenExit() {
	defer func() { fmt.Println("recovered", recover()) }()
	defer runtime.Goexit()
	panic("one")
}

func recoveredThenExit() {
	defer runtime.Goexit()
	defer func() { fmt.Println("recovered", recover()) }()
	panic("one")
}

func nested() {
	defer func() { fmt.Println("outer recovered", recover()) }()
	exitThenRecovered()
	fmt.Println("not reached in nested")
}

func in(f func()) {
	done := make(chan bool)
	go func() {
		defer close(done)
		defer fmt.Println("goroutine's defer")
		f()
		fmt.Println("not reached")
	}()
	<-done
}

func numbers(yield func(int) bool) {
	if !yield(1) {
		return
	}
	runtime.Goexit()
}

var once sync.Once

var cases = []struct {
	name string
	run  func()
}{
	{"alone", func() { runtime.Goexit() }},
	{"defers run", func() { defer fmt.Println("deferred"); runtime.Goexit() }},
	{"recover sees nil", func() {
		defer func() { fmt.Println("recovered", recover()) }()
		runtime.Goexit()
	}},
	{"other sleeping", func() {
		go func() { time.Sleep(5 * time.Millisecond); fmt.Println("still running") }()
		runtime.Goexit()
	}},
	{"other computing", func() {
		go func() {
			n := 0
			for i := range 50_000_000 {
				n += i & 3
			}
			fmt.Println("computed", n)
		}()
		runtime.Goexit()
	}},
	{"other finished", func() {
		done := make(chan bool)
		go func() { fmt.Println("finished"); close(done) }()
		<-done
		time.Sleep(2 * time.Millisecond)
		runtime.Goexit()
	}},
	{"other blocked before", func() {
		c := make(chan int)
		go func() { <-c }()
		time.Sleep(2 * time.Millisecond)
		runtime.Goexit()
	}},
	{"other blocks after", func() {
		c := make(chan int)
		go func() { time.Sleep(3 * time.Millisecond); fmt.Println("blocking"); <-c }()
		runtime.Goexit()
	}},
	{"blocked on select", func() {
		go func() { select {} }()
		runtime.Goexit()
	}},
	{"blocked on nil channel", func() {
		var c chan int
		go func() { <-c }()
		runtime.Goexit()
	}},
	{"blocked on mutex", func() {
		var mu sync.Mutex
		mu.Lock()
		go func() { mu.Lock() }()
		runtime.Goexit()
	}},
	{"blocked on wait group", func() {
		var wg sync.WaitGroup
		wg.Add(1)
		go func() { wg.Wait() }()
		runtime.Goexit()
	}},
	{"other panics", func() {
		go func() { time.Sleep(3 * time.Millisecond); panic(level(3)) }()
		runtime.Goexit()
	}},
	{"other exits 0", func() {
		go func() { time.Sleep(3 * time.Millisecond); fmt.Println("exiting"); os.Exit(0) }()
		runtime.Goexit()
	}},
	{"other exits 7", func() {
		go func() { time.Sleep(3 * time.Millisecond); os.Exit(7) }()
		runtime.Goexit()
	}},
	{"other calls Goexit", func() {
		go func() { defer fmt.Println("other deferred"); runtime.Goexit() }()
		runtime.Goexit()
	}},
	{"defer panics", func() { defer func() { panic("in defer") }(); runtime.Goexit() }},
	{"defer panics and recovers", func() {
		defer fmt.Println("last")
		defer func() {
			defer func() { fmt.Println("recovered", recover()) }()
			panic("in defer")
		}()
		runtime.Goexit()
	}},
	{"later defer recovers the panic", func() {
		defer func() { fmt.Println("recovered", recover()) }()
		defer func() { panic("in defer") }()
		runtime.Goexit()
	}},
	{"goexit while panicking", func() {
		defer runtime.Goexit()
		panic("replaced")
	}},
	{"goexit while panicking with another left", func() {
		go func() { time.Sleep(3 * time.Millisecond); fmt.Println("still running") }()
		defer runtime.Goexit()
		panic("replaced")
	}},
	{"timer func pending", func() {
		time.AfterFunc(3*time.Millisecond, func() { fmt.Println("fired") })
		runtime.Goexit()
	}},
	{"timer func exits", func() {
		time.AfterFunc(3*time.Millisecond, func() { fmt.Println("fired"); os.Exit(3) })
		runtime.Goexit()
	}},
	{"ticker with a reader", func() {
		t := time.NewTicker(time.Millisecond)
		go func() {
			for range 3 {
				<-t.C
				fmt.Println("tick")
			}
			t.Stop()
		}()
		runtime.Goexit()
	}},
	{"context timeout", func() {
		ctx, cancel := context.WithTimeout(context.Background(), 3*time.Millisecond)
		go func() { defer cancel(); <-ctx.Done(); fmt.Println(ctx.Err()) }()
		runtime.Goexit()
	}},
	{"workers pass values", func() {
		c := make(chan int)
		go func() {
			defer close(c)
			for i := range 3 {
				c <- i
			}
		}()
		go func() {
			for v := range c {
				fmt.Println("got", v)
			}
		}()
		runtime.Goexit()
	}},
	{"defer waits for the other", func() {
		done := make(chan bool)
		go func() { time.Sleep(3 * time.Millisecond); fmt.Println("done"); close(done) }()
		defer func() { <-done; fmt.Println("waited") }()
		runtime.Goexit()
	}},
	{"defer blocks for ever", func() {
		defer func() { select {} }()
		runtime.Goexit()
	}},
	{"number of goroutines", func() {
		go func() { time.Sleep(3 * time.Millisecond); fmt.Println(runtime.NumGoroutine()) }()
		runtime.Goexit()
	}},
	{"from a nested call", func() {
		func() {
			defer fmt.Println("inner")
			func() { runtime.Goexit() }()
			fmt.Println("not reached")
		}()
		fmt.Println("not reached")
	}},
	{"starts more goroutines", func() {
		go func() {
			time.Sleep(time.Millisecond)
			go func() { time.Sleep(time.Millisecond); fmt.Println("grandchild") }()
		}()
		runtime.Goexit()
	}},
	{"no goexit, main returns", func() {
		go func() { time.Sleep(time.Hour) }()
	}},
	{"no goexit, main blocks", func() { select {} }},
	{"fatal in other", func() {
		go func() {
			time.Sleep(time.Millisecond)
			var mu sync.Mutex
			mu.Unlock()
		}()
		runtime.Goexit()
	}},
	{"a panic in a defer, recovered", func() { exitThenRecovered(); fmt.Println("not reached") }},
	{"the same in a goroutine", func() { in(exitThenRecovered) }},
	{"exit replaces a panic", func() { panicThenExit(); fmt.Println("not reached") }},
	{"the same in another goroutine", func() { in(panicThenExit) }},
	{"exit after recovering", func() { recoveredThenExit(); fmt.Println("not reached") }},
	{"nested frames in a goroutine", func() { in(nested) }},
	{"nested frames", func() { nested(); fmt.Println("not reached") }},
	{"panic, exit, panic", func() {
		defer func() { panic("two") }()
		defer runtime.Goexit()
		panic("one")
	}},
	{"panic, exit, panic, recovered", func() {
		defer func() { fmt.Println("recovered", recover()) }()
		defer func() { panic("two") }()
		defer runtime.Goexit()
		panic("one")
	}},
	{"exit, panic, panic", func() {
		defer func() { panic("two") }()
		defer func() { panic("one") }()
		runtime.Goexit()
	}},
	{"a defer recovers its own panic", func() {
		defer fmt.Println("main's defer")
		func() {
			defer func() {
				func() {
					defer func() { fmt.Println("recovered", recover()) }()
					panic("inner")
				}()
				fmt.Println("defer goes on")
			}()
			runtime.Goexit()
		}()
		fmt.Println("not reached")
	}},
	{"exit twice", func() { defer runtime.Goexit(); runtime.Goexit() }},
	{"exit from a defer", func() { defer runtime.Goexit() }},
	{"exit in a range function", func() {
		for n := range numbers {
			fmt.Println(n)
		}
		fmt.Println("not reached")
	}},
	{"exit in a pulled iterator", func() {
		defer fmt.Println("main's defer")
		next, stop := iter.Pull(numbers)
		defer stop()
		fmt.Println(next())
		fmt.Println(next())
		fmt.Println("not reached")
	}},
	{"exit in sync.Once", func() {
		in(func() { once.Do(func() { runtime.Goexit() }) })
		once.Do(func() { fmt.Println("not reached") })
		fmt.Println("once done")
	}},
	{"exit in WaitGroup.Go", func() { var wg sync.WaitGroup; wg.Go(func() { runtime.Goexit() }); wg.Wait(); fmt.Println("waited") }},
	{"signals wanted", func() {
		c := make(chan os.Signal, 1)
		signal.Notify(c, os.Interrupt)
		go func() { time.Sleep(20 * time.Millisecond); fmt.Println("other done"); os.Exit(4) }()
		runtime.Goexit()
	}},
	{"main's thread locked", func() {
		runtime.LockOSThread()
		go func() { time.Sleep(time.Millisecond); fmt.Println("other") }()
		runtime.Goexit()
	}},
	{"main unlocks as it exits", func() {
		var mu sync.Mutex
		mu.Lock()
		go func() { mu.Lock(); fmt.Println("locked") }()
		defer mu.Unlock()
		runtime.Goexit()
	}},
	{"a pipe", func() {
		r, w, _ := os.Pipe()
		go func() { b := make([]byte, 1); r.Read(b); fmt.Println("read", b[0]); os.Exit(5) }()
		go func() { time.Sleep(3 * time.Millisecond); w.Write([]byte{7}) }()
		runtime.Goexit()
	}},
	{"a goroutine recovers", func() {
		c := make(chan int)
		go func() {
			defer func() { fmt.Println("recovered", recover()) }()
			time.Sleep(time.Millisecond)
			close(c)
			close(c)
		}()
		defer func() { <-c }()
		runtime.Goexit()
	}},
	{"a defer exits the program", func() { defer os.Exit(6); runtime.Goexit() }},
	{"a defer recovers a nil dereference", func() { defer func() { defer func() { recover() }(); var p *int; *p = 1 }(); runtime.Goexit() }},
	{"chain 1", func() {
		defer func() { panic("three") }()
		defer func() { fmt.Println("recovered", recover()) }()
		defer func() { panic("two") }()
		defer runtime.Goexit()
		panic("one")
	}},
	{"chain 2", func() {
		defer func() { panic("two") }()
		defer func() { fmt.Println("recovered", recover()); runtime.Goexit() }()
		panic("one")
	}},
	{"chain 3", func() {
		defer func() { panic("two") }()
		func() {
			defer func() { fmt.Println("recovered", recover()) }()
			defer func() { panic("one") }()
			runtime.Goexit()
		}()
		fmt.Println("not reached")
	}},
	{"chain 4", func() {
		defer func() { fmt.Println("recovered", recover()) }()
		func() {
			defer func() { panic("one") }()
			runtime.Goexit()
		}()
		fmt.Println("not reached")
	}},
	{"chain 5", func() {
		defer func() { panic("one") }()
		defer runtime.Goexit()
		defer runtime.Goexit()
		panic("one")
	}},
	{"chain 6", func() {
		v := errors.New("the same")
		defer func() { panic(v) }()
		defer runtime.Goexit()
		panic(v)
	}},
	{"chain 7", func() {
		defer func() { panic("last") }()
		defer func() {
			defer runtime.Goexit()
			panic("inner")
		}()
		panic("outer")
	}},
	{"chain 8", func() {
		defer fmt.Println("main's defer")
		for n := range numbers {
			defer func() { fmt.Println("recovered", recover()) }()
			defer func() { panic(n) }()
		}
		fmt.Println("not reached")
	}},
	{"chain 9", func() {
		defer func() {
			defer func() { fmt.Println("recovered", recover()) }()
			runtime.Goexit()
		}()
		panic("one")
	}},
	{"chain 10", func() {
		defer func() { fmt.Println("recovered", recover()) }()
		defer func() {
			defer func() { fmt.Println("recovered", recover()) }()
			defer func() { panic("two") }()
			runtime.Goexit()
		}()
		panic("one")
	}},
	{"finalizers", func() {
		for range 1000 {
			runtime.SetFinalizer(new([64]int), func(*[64]int) { fmt.Println("finalized"); os.Exit(5) })
		}
		go func() {
			for {
				runtime.GC()
				time.Sleep(time.Millisecond)
			}
		}()
		runtime.Goexit()
	}},
}

func init() {
	if len(os.Args) == 3 {
		defer fmt.Println("init's defer")
		runtime.Goexit()
	}
}

func message(report string) string {
	last := ""
	for line := range strings.Lines(report) {
		line = strings.TrimSpace(line)
		if strings.HasPrefix(line, "goroutine ") {
			break
		}
		if strings.HasPrefix(line, "panic: ") || strings.HasPrefix(line, "fatal error: ") {
			last, _, _ = strings.Cut(line, " [recovered")
		}
	}
	return last
}

func ending(self, name string, args ...string) {
	cmd := exec.Command(self, args...)
	var out, errs strings.Builder
	cmd.Stdout, cmd.Stderr = &out, &errs
	err := cmd.Run()
	fmt.Printf("%s: %q %q %v\n", name, out.String(), message(errs.String()), err)
}

func main() {
	if len(os.Args) == 2 {
		i, _ := strconv.Atoi(os.Args[1])
		cases[i].run()
		return
	}
	self, err := os.Executable()
	if err != nil {
		panic(err)
	}
	ending(self, "exit in init", "in", "init")
	for i, c := range cases {
		ending(self, c.name, strconv.Itoa(i))
	}
}
