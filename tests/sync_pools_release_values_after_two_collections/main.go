package main

import (
	"fmt"
	"runtime"
	"sync"
)

func main() {
	var p sync.Pool
	p.Put(1)
	p.Put(2)
	runtime.GC()
	runtime.GC()
	fmt.Println("empty", p.Get() == nil)
	p.New = func() any { return 3 }
	p.Put(4)
	runtime.GC()
	runtime.GC()
	fmt.Println("new", p.Get())
}
