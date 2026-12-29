package main

import (
	"fmt"
	"unsafe"
)

type pair[A, B any] struct {
	a A
	b *B
}

type long[A, B, C, D, E, F any] struct {
	count int
	bits  uint8
	last  *F
}

type owner struct{ held struct{ value *int } }

func find[A, B, C, D, E, F any](p unsafe.Pointer) *long[A, B, C, D, E, F] {
	return (*long[A, B, C, D, E, F])(p)
}

func main() {
	held := struct {
		f0  map[string]pair[int, string]
		f1  map[string]pair[int, string]
		f2  map[string]pair[int, string]
		f3  map[string]pair[int, string]
		f4  map[string]pair[int, string]
		f5  map[string]pair[int, string]
		f6  map[string]pair[int, string]
		f7  map[string]pair[int, string]
		f8  map[string]pair[int, string]
		f9  map[string]pair[int, string]
		f10 map[string]pair[int, string]
		f11 map[string]pair[int, string]
	}{}
	word := "kept"
	p := unsafe.Pointer(&held)
	*(*struct {
		f0  map[string]pair[int, string]
		f1  map[string]pair[int, string]
		f2  map[string]pair[int, string]
		f3  map[string]pair[int, string]
		f4  map[string]pair[int, string]
		f5  map[string]pair[int, string]
		f6  map[string]pair[int, string]
		f7  map[string]pair[int, string]
		f8  map[string]pair[int, string]
		f9  map[string]pair[int, string]
		f10 map[string]pair[int, string]
		f11 map[string]pair[int, string]
	})(p) = struct {
		f0  map[string]pair[int, string]
		f1  map[string]pair[int, string]
		f2  map[string]pair[int, string]
		f3  map[string]pair[int, string]
		f4  map[string]pair[int, string]
		f5  map[string]pair[int, string]
		f6  map[string]pair[int, string]
		f7  map[string]pair[int, string]
		f8  map[string]pair[int, string]
		f9  map[string]pair[int, string]
		f10 map[string]pair[int, string]
		f11 map[string]pair[int, string]
	}{f3: map[string]pair[int, string]{"three": {3, &word}}}
	fmt.Println(len(held.f0), held.f3["three"].a, *held.f3["three"].b)

	type table = long[map[string]pair[int, string], pair[pair[int, string], pair[string, int]], []map[int]pair[int, int], [4]pair[string, string], func(pair[int, int]) pair[int, string], chan pair[int, map[string]int]]
	var t table
	q := unsafe.Pointer(&t)
	*(*table)(q) = table{count: 4, bits: 0xf0}
	*find[map[string]pair[int, string], pair[pair[int, string], pair[string, int]], []map[int]pair[int, int], [4]pair[string, string], func(pair[int, int]) pair[int, string], chan pair[int, map[string]int]](q) = table{count: t.count + 1, bits: t.bits}
	fmt.Println(t.count, t.bits)

	r := unsafe.Pointer(&t.count)
	*(*int)(r) += 10
	*(*int)(r) -= 2
	*(*int)(r) *= 3
	*(*int)(r) &= 0x2e
	*(*int)(r) |= 0x40
	*(*int)(r) ^= 1
	*(*int)(r)++
	*(*int)(unsafe.Add(r, 0)) = *(*int)(r) + 1
	fmt.Println(t.count)

	n := 1
	o := owner{}
	o.held.value = &n
	*o.held.value = 2
	*o.held.value += 5
	fmt.Println(n)
}
