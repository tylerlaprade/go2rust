package main

import (
	"fmt"
	"os"
	"runtime"
	"runtime/metrics"
	"sync"
	"time"
)

func now() {
	s := []metrics.Sample{{Name: "/sched/gomaxprocs:threads"}, {Name: "/godebug/non-default-behavior/containermaxprocs:events"}, {Name: "/godebug/non-default-behavior/updatemaxprocs:events"}}
	metrics.Read(s)
	fmt.Println(runtime.NumCPU(), runtime.GOMAXPROCS(0), s[0].Value.Uint64(), s[1].Value.Uint64(), s[2].Value.Uint64())
}

func follow(during time.Duration) {
	last := 0
	for start := time.Now(); time.Since(start) < during; time.Sleep(50 * time.Millisecond) {
		if n := runtime.GOMAXPROCS(0); n != last {
			fmt.Println("now", n)
			last = n
		}
	}
}

func busy() {
	last := runtime.GOMAXPROCS(0)
	fmt.Println("busy", last)
	for start := time.Now(); time.Since(start) < 8*time.Second; {
		if n := runtime.GOMAXPROCS(0); n != last {
			fmt.Println("busy", n)
			last = n
		}
	}
}

func main() {
	now()
	switch {
	case len(os.Args) < 2:
	case os.Args[1] == "follow":
		follow(10 * time.Second)
	case os.Args[1] == "busy":
		busy()
	case os.Args[1] == "chosen":
		fmt.Println("chose 3 over", runtime.GOMAXPROCS(3))
		follow(5 * time.Second)
		runtime.SetDefaultGOMAXPROCS()
		now()
		follow(3 * time.Second)
	case os.Args[1] == "raise":
		runtime.GOMAXPROCS(1)
		var arrived, done sync.WaitGroup
		meet := make(chan bool)
		for range 3 {
			arrived.Add(1)
			done.Go(func() { arrived.Done(); <-meet })
		}
		runtime.GOMAXPROCS(4)
		arrived.Wait()
		close(meet)
		done.Wait()
		now()
	}
}
