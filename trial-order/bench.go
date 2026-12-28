package main

import (
	"fmt"
	"hash/crc32"
	"os"
	"runtime"
	"sync"
	"time"
)

var sink uint32

func pingPong(rounds int) {
	a, b := make(chan int), make(chan int)
	go func() {
		for x := range a {
			b <- x
		}
		close(b)
	}()
	for range rounds {
		a <- 1
		<-b
	}
	close(a)
	<-b
}

func work(goroutines, pieces int) {
	jobs, results := make(chan int), make(chan uint32, goroutines)
	var w sync.WaitGroup
	for range goroutines {
		w.Go(func() {
			buffer := make([]byte, 4096)
			sum := uint32(0)
			for i := range jobs {
				buffer[i%4096]++
				for range 8 {
					sum = crc32.Update(sum, crc32.IEEETable, buffer)
				}
			}
			results <- sum
		})
	}
	for i := range pieces {
		jobs <- i
	}
	close(jobs)
	w.Wait()
	close(results)
	for r := range results {
		sink ^= r
	}
}

func waiting(n int) {
	var started, ended sync.WaitGroup
	hold := make(chan bool)
	started.Add(n)
	for range n {
		ended.Go(func() { started.Done(); <-hold })
	}
	started.Wait()
	close(hold)
	ended.Wait()
}

func sum(n int) int {
	if n < 2 {
		return n
	}
	c := make(chan int, 1)
	go func() { c <- sum(n - 1) }()
	right := sum(n - 2)
	return <-c + right
}

func split(data []uint32, depth int) uint32 {
	if depth == 0 {
		s := uint32(1)
		for range 40 {
			for _, x := range data {
				s = s*31 + x
			}
		}
		return s
	}
	c := make(chan uint32)
	go func() { c <- split(data[:len(data)/2], depth-1) }()
	right := split(data[len(data)/2:], depth-1)
	return <-c ^ right
}

func measure(name string, n int, f func()) {
	start := time.Now()
	f()
	fmt.Printf("BENCH %s %.1f\n", name, float64(time.Since(start).Nanoseconds())/float64(n)/1000)
}

func main() {
	procs := runtime.GOMAXPROCS(0)
	data := make([]uint32, 1<<18)
	measure("ping-pong", 200000, func() { pingPong(200000) })
	measure("start-and-wait", 50000, func() {
		for range 50000 {
			done := make(chan bool)
			go func() { done <- true }()
			<-done
		}
	})
	measure("work-few", 20000, func() { work(procs, 20000) })
	measure("work-1000", 20000, func() { work(1000, 20000) })
	measure("split", 20, func() {
		for range 20 {
			sink ^= split(data, 5)
		}
	})
	measure("tree", 5, func() {
		for range 5 {
			sum(18)
		}
	})
	measure("200-waiting", 100, func() {
		for range 100 {
			waiting(200)
		}
	})
	n := 100000
	if len(os.Args) > 1 {
		n = 20000
	}
	measure("100000-first", 1, func() { waiting(n) })
	measure("100000-again", 1, func() { waiting(n) })
	measure("ping-pong-after", 200000, func() { pingPong(200000) })
	fmt.Println(sink)
}
