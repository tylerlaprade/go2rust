package main

import (
	"encoding/binary"
	"fmt"
	"runtime"
	"sort"
	"time"
	"unsafe"
)

type block struct {
	data [1 << 20]byte
}

// Bytes, and other values without pointers, that happen to hold objects'
// addresses do not keep them alive: the collector does not look for
// pointers in them.
var (
	bytes = make([]byte, 3*8)
	words = make([]uint64, 3)
	trio  = new(struct{ a, b, c uintptr })
)

func main() {
	freed := make(chan string, 9)
	done := make(chan bool)
	go func() {
		for _, name := range []string{"bytes", "words", "trio"} {
			for i := range 3 {
				b := new(block)
				runtime.SetFinalizer(b, func(*block) { freed <- name })
				addr := uintptr(unsafe.Pointer(b))
				switch name {
				case "bytes":
					binary.LittleEndian.PutUint64(bytes[8*i:], uint64(addr))
				case "words":
					words[i] = uint64(addr)
				case "trio":
					*(*uintptr)(unsafe.Add(unsafe.Pointer(trio), 8*i)) = addr
				}
			}
		}
		done <- true
	}()
	<-done
	// Each kind of value holds three addresses; once one of the three
	// objects is freed, the value did not keep it alive.
	seen := map[string]bool{}
	deadline := time.After(5 * time.Second)
	for len(seen) < 3 {
		runtime.GC()
		select {
		case name := <-freed:
			seen[name] = true
		case <-time.After(10 * time.Millisecond):
		case <-deadline:
			var names []string
			for name := range seen {
				names = append(names, name)
			}
			sort.Strings(names)
			fmt.Println("freed only from", names)
			return
		}
	}
	fmt.Println("freed from bytes, words and a struct of uintptrs")
	runtime.KeepAlive(bytes)
	runtime.KeepAlive(words)
	runtime.KeepAlive(trio)
}
