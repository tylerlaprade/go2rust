package main

import (
	"fmt"
	"math"
	"unsafe"
)

func try(name string, f func()) {
	defer func() {
		fmt.Println(name+":", recover())
	}()
	f()
}

func main() {
	var arr [4]byte
	copy(arr[:], "go!?")
	s := unsafe.Slice(&arr[0], len(arr))
	fmt.Println(string(s), len(s), cap(s))
	fmt.Println(unsafe.String(&arr[0], 3))
	fmt.Println(unsafe.Slice((*int)(nil), 0) == nil, unsafe.String(nil, 0) == "")

	try("nil slice ptr", func() { _ = unsafe.Slice((*int)(nil), 1) })
	neg := -1
	try("negative slice len", func() { _ = unsafe.Slice(new(byte), neg) })
	var huge uint64 = math.MaxUint64
	try("huge slice len", func() { _ = unsafe.Slice(new(byte), huge) })
	try("overflowing size", func() { _ = unsafe.Slice(new(uint64), math.MaxInt64/4) })
	try("nil string ptr", func() { _ = unsafe.String(nil, 2) })
	try("negative string len", func() { _ = unsafe.String(new(byte), neg) })

	var np *[2]int
	try("&*nil", func() { _ = &*np })
	var pp *int
	try("&*nil int", func() {
		q := &*pp
		fmt.Println("not reached", q)
	})
}
