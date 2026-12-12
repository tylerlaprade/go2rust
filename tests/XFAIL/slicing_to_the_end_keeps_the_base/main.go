// A slice or string sliced to nothing at its end keeps its base address,
// as gc's does: s[len(s):] does not point past the backing array, where
// it would keep the next object alive (Go's test/slicecap.go).
package main

import (
	"fmt"
	"unsafe"
)

func base(s string) uintptr { return *(*uintptr)(unsafe.Pointer(&s)) }

func sbase(s []int32) uintptr { return *(*uintptr)(unsafe.Pointer(&s)) }

func main() {
	hello := string([]byte("hello"))
	five := 5
	fmt.Println(base(hello[5:]) == base(hello), base(hello[five:]) == base(hello), base(hello[2:][3:]) == base(hello))
	fmt.Println(base(hello[1:]) == base(hello)+1)

	ints := []int32{1, 2, 3, 4, 5}
	fmt.Println(sbase(ints[5:]) == sbase(ints), sbase(ints[five:five]) == sbase(ints), sbase(ints[2:2:2]) == sbase(ints))
	fmt.Println(sbase(ints[2:]) == sbase(ints)+8, sbase(ints[2:2]) == sbase(ints)+8)

	arr := [3]int32{1, 2, 3}
	fmt.Println(sbase(arr[3:]) == sbase(arr[:]), sbase(arr[1:]) == sbase(arr[:])+4)
}
