package main

import (
	"fmt"
	"math/rand"
	"os"
	"runtime"
	"runtime/metrics"
	"sync"
	"syscall"
	"time"
	"unsafe"
)

func report() {
	samples := []metrics.Sample{
		{Name: "/sched/gomaxprocs:threads"},
		{Name: "/godebug/non-default-behavior/containermaxprocs:events"},
		{Name: "/godebug/non-default-behavior/updatemaxprocs:events"},
	}
	metrics.Read(samples)
	fmt.Print("processors ", runtime.NumCPU(), " workers ", runtime.GOMAXPROCS(0))
	for _, s := range samples {
		fmt.Print(" ", s.Value.Uint64())
	}
	fmt.Println()
}

func follow(during time.Duration, pause func()) {
	last := 0
	for start := time.Now(); time.Since(start) < during; pause() {
		if n := runtime.GOMAXPROCS(0); n != last {
			fmt.Println("now", n)
			last = n
		}
	}
}

func sleep() { time.Sleep(50 * time.Millisecond) }

func awaitWorkers(n int) {
	for start := time.Now(); runtime.GOMAXPROCS(0) != n && time.Since(start) < 5*time.Second; {
		sleep()
	}
	report()
}

func useProcessors(mask uint64) {
	runtime.LockOSThread()
	defer runtime.UnlockOSThread()
	entries, err := os.ReadDir("/proc/self/task")
	if err != nil {
		panic(err)
	}
	for _, e := range entries {
		var thread uintptr
		fmt.Sscan(e.Name(), &thread)
		_, _, errno := syscall.RawSyscall(syscall.SYS_SCHED_SETAFFINITY, thread, unsafe.Sizeof(mask), uintptr(unsafe.Pointer(&mask)))
		if errno != 0 && errno != syscall.ESRCH {
			panic(errno)
		}
	}
}

func main() {
	rand.Seed(1)
	report()
	mode := "report"
	if len(os.Args) > 1 {
		mode = os.Args[1]
	}
	switch mode {
	case "report":
	case "follow":
		follow(10*time.Second, sleep)
	case "spin":
		follow(10*time.Second, func() {})
	case "choose":
		fmt.Println("chose 3 over", runtime.GOMAXPROCS(3))
		follow(5*time.Second, sleep)
		runtime.SetDefaultGOMAXPROCS()
		report()
		follow(4*time.Second, sleep)
	case "narrow":
		useProcessors(1)
		runtime.SetDefaultGOMAXPROCS()
		report()
		useProcessors(7)
		awaitWorkers(3)
		fmt.Println("chose 3 over", runtime.GOMAXPROCS(3))
		useProcessors(1)
		follow(3*time.Second, sleep)
	case "raise":
		runtime.GOMAXPROCS(1)
		var arrived, done sync.WaitGroup
		meet := make(chan bool)
		for range 3 {
			arrived.Add(1)
			done.Go(func() {
				arrived.Done()
				<-meet
			})
		}
		runtime.GOMAXPROCS(4)
		arrived.Wait()
		close(meet)
		done.Wait()
		report()
	default:
		panic("no mode " + mode)
	}
}
