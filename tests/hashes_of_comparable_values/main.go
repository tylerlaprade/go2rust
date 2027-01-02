package main

import (
	"fmt"
	"hash/maphash"
	"runtime"
	"sync"
	"unique"
	"weak"
)

type point struct {
	X, Y int
	Name string
}

func main() {
	seed := maphash.MakeSeed()
	var h maphash.Hash
	h.SetSeed(seed)
	long := make([]byte, 1000)
	for i := range long {
		long[i] = byte(i * 7)
	}
	for i := 0; i < len(long); i += 13 {
		h.Write(long[i:min(i+13, len(long))])
	}
	fmt.Println("chunks", h.Sum64() == maphash.Bytes(seed, long))
	fmt.Println("string", maphash.String(seed, "gopher") == maphash.Bytes(seed, []byte("gopher")))
	fmt.Println("comparable", maphash.Comparable(seed, point{1, 2, "a"}) == maphash.Comparable(seed, point{1, 2, string([]byte{'a'})}))
	fmt.Println("differs", maphash.Comparable(seed, point{1, 2, "a"}) != maphash.Comparable(seed, point{2, 1, "a"}))
	low := map[uint64]int{}
	seen := map[uint64]bool{}
	for i := 0; i < 10000; i++ {
		s := maphash.String(seed, fmt.Sprint("key", i))
		low[s%16]++
		seen[s] = true
	}
	even := true
	for _, n := range low {
		even = even && n > 450 && n < 800
	}
	fmt.Println("spread", len(low), even, len(seen))
	pairs := 0
	for i := byte(0); i < 200; i++ {
		a := []byte{0, 0, 0, 0, 0, 0, 0, i, 0, 0, 0, 0, 0, 0, 0, 0}
		b := []byte{0, 0, 0, 0, 0, 0, 0, i ^ 0x80, 0, 0, 0x40, 0, 0, 0, 0, 0}
		if maphash.Bytes(seed, a) == maphash.Bytes(seed, b) {
			pairs++
		}
	}
	fmt.Println("crafted collisions", pairs)
	u, v := unique.Make("x"), unique.Make(string([]byte{'x'}))
	fmt.Println("unique", u == v, u.Value())
	p := new(int)
	w := weak.Make(p)
	fmt.Println("weak", w.Value() == p)
	runtime.KeepAlive(p)
	var wg sync.WaitGroup
	total := make([]int, 4)
	for i := range total {
		wg.Go(func() { total[i] = i * i })
	}
	wg.Wait()
	fmt.Println("wg.Go", total)
	runtime.SetDefaultGOMAXPROCS()
	fmt.Println("procs", runtime.GOMAXPROCS(0) > 0)
}
