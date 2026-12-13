package main

import (
	"fmt"
	"runtime"
	"runtime/debug"
)

func main() {
	var before, after debug.GCStats
	debug.ReadGCStats(&before)
	runtime.GC()
	debug.ReadGCStats(&after)
	fmt.Println("runtime.GC is counted:", after.NumGC > before.NumGC)

	debug.FreeOSMemory()
	debug.ReadGCStats(&before)
	fmt.Println("FreeOSMemory collects:", before.NumGC > after.NumGC)

	old := debug.SetGCPercent(50)
	fmt.Println("GOGC was", old)
	fmt.Println("GOGC was", debug.SetGCPercent(-1))
	runtime.GC()
	debug.ReadGCStats(&after)
	fmt.Println("runtime.GC collects with GOGC off:", after.NumGC > before.NumGC)
	fmt.Println("GOGC was", debug.SetGCPercent(old))

	var m runtime.MemStats
	runtime.ReadMemStats(&m)
	fmt.Println("MemStats agrees:", int64(m.NumGC) >= after.NumGC)
}
