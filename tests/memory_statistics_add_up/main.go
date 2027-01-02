package main

import (
	"fmt"
	"runtime"
	"runtime/debug"
)

var kept [][]byte

func read() runtime.MemStats {
	var m runtime.MemStats
	runtime.ReadMemStats(&m)
	return m
}

func check(when string, m runtime.MemStats) {
	fmt.Println(when,
		m.HeapInuse+m.HeapIdle == m.HeapSys,
		m.HeapReleased <= m.HeapIdle,
		m.HeapAlloc <= m.HeapSys,
		m.HeapSys <= m.Sys)
}

func main() {
	falls := 0
	before := read()
	for range 200 {
		for range 64 {
			kept = append(kept, make([]byte, 16<<10))
		}
		if len(kept) > 1000 {
			kept = nil
		}
		now := read()
		if now.TotalAlloc < before.TotalAlloc {
			falls++
		}
		before = now
	}
	fmt.Println("the total fell", falls, "times")
	allocated := read().TotalAlloc
	fmt.Println(allocated >= 200*64*16<<10, allocated < 2*200*64*16<<10)

	big := make([]byte, 64<<20)
	big[len(big)-1] = 1
	check("with a big slice", read())
	runtime.KeepAlive(big)
	big, kept = nil, nil
	runtime.GC()
	after := read()
	check("collected", after)
	fmt.Println(after.TotalAlloc >= allocated+64<<20)
	debug.FreeOSMemory()
	released := read()
	check("given back", released)
	fmt.Println(released.HeapAlloc < 1<<30, released.TotalAlloc >= after.TotalAlloc)
}
