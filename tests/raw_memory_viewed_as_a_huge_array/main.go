package main

import (
	"fmt"
	"math/bits"
	"unsafe"
)

const most = 1<<(31+19*(bits.UintSize/64)) - 1

type raw [most]byte

type page struct {
	id    uint64
	items [most / 16]uint64
}

type numbers struct {
	n int
	p unsafe.Pointer
}

func (n numbers) all() []int32 { return (*[most / 8]int32)(n.p)[:n.n:n.n] }

func view(p unsafe.Pointer, size, room int) []byte { return (*raw)(p)[:size:room] }

func main() {
	memory := []byte("some raw memory")
	p := unsafe.Pointer(&memory[0])
	b := view(p, 4, 8)
	fmt.Println(string(b), len(b), cap(b))
	copy(view(p, 4, 4), "more")
	b = append(b, '-')
	fmt.Println(string(memory), len((*raw)(p)) == most)
	(*raw)(p)[5] = 'R'
	fmt.Println(string(memory), (*raw)(p)[5] == 'R', &(*raw)(p)[9] == &memory[9])

	values := []int32{1, 2, 3, 4}
	n := numbers{3, unsafe.Pointer(&values[0])}
	n.all()[1] = 20
	fmt.Println(n.all(), values, cap(n.all()))

	texts := []string{"a", "b", "c"}
	huge := (*[1 << 30]string)(unsafe.Pointer(&texts[0]))
	huge[2] = "z"
	fmt.Println(huge[:2:2], texts)
	words := []uint64{7, 8, 9}
	first := (*page)(unsafe.Pointer(&words[0]))
	first.items[1]++
	fmt.Println(first.id, first.items[:2:2], words)
	fmt.Printf("%T %T\n", (*raw)(nil), (*[1 << 20]byte)(nil))
	var none *raw
	defer func() { fmt.Println(recover()) }()
	fmt.Println(len(none), none[:0:0] == nil)
}
