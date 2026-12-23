package main

import (
	"fmt"
	"sync/atomic"
)

type flags struct {
	state uint32
}

func (f *flags) set(mask uint32) uint32 {
	return atomic.OrUint32(&f.state, mask)
}

func (f *flags) keep(mask uint32) uint32 {
	return atomic.AndUint32(&f.state, mask)
}

func main() {
	f := &flags{state: 1}
	fmt.Println(f.set(6), f.state)
	fmt.Println(f.keep(3), f.state)

	var narrow int32 = -1
	fmt.Println(atomic.AndInt32(&narrow, 12), narrow)
	atomic.OrInt32(&narrow, 1)
	fmt.Println(narrow)

	var wide int64 = 5
	fmt.Println(atomic.OrInt64(&wide, 1<<40), atomic.AndInt64(&wide, 1<<40), wide)

	var unsigned uint64 = 1 << 63
	fmt.Println(atomic.OrUint64(&unsigned, 1), atomic.AndUint64(&unsigned, 1), unsigned)

	var address uintptr = 8
	fmt.Println(atomic.OrUintptr(&address, 4), atomic.AndUintptr(&address, 4), address)
}
