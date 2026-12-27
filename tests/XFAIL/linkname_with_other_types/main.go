package main

import (
	"fmt"
	"unsafe"

	"linkname_with_other_types/shapes"
)

//go:linkname newNamed linkname_with_other_types/shapes.newSided
func newNamed(name string) shapes.Named

//go:linkname advance linkname_with_other_types/shapes.advance
func advance(c unsafe.Pointer, by int) unsafe.Pointer

//go:linkname lookup linkname_with_other_types/shapes.lookup
func lookup(names []string, name string) (shapes.Named, unsafe.Pointer, bool)

type handle uintptr

type tags []string

//go:linkname open linkname_with_other_types/shapes.open
func open(p string, t tags) (handle, string)

//go:linkname closeHandle linkname_with_other_types/shapes.closeHandle
func closeHandle(h handle) shapes.Handle

type num int

type entry struct {
	Key   num
	Marks [2]num
}

//go:linkname total linkname_with_other_types/shapes.total
func total(byName map[string]num, more ...num) (num, map[num]string)

//go:linkname spread linkname_with_other_types/shapes.spread
func spread(nums ...shapes.Num) int

//go:linkname gather linkname_with_other_types/shapes.gather
func gather(nums []num) int

//go:linkname feed linkname_with_other_types/shapes.feed
func feed(c chan num, f func(num) num, e entry) (<-chan num, [2]num)

func main() {
	fmt.Println(newNamed("square").Name())

	c := &shapes.Counter{Count: 1, Step: 2}
	same := (*shapes.Counter)(advance(unsafe.Pointer(c), 3))
	same.Step = 5
	fmt.Println(c.Count, c.Step, same == c)

	n, p, ok := lookup([]string{"a", "b"}, "b")
	fmt.Println(n.Name(), (*shapes.Counter)(p).Count, ok)
	n, p, ok = lookup(nil, "b")
	fmt.Println(n == nil, p == nil, ok)

	h, name := open("file", tags{"new"})
	fmt.Println(h, name, closeHandle(h))

	byName, more := map[string]num{"a": 1, "b": 2}, []num{3, 4}
	n1, names := total(byName, more...)
	fmt.Println(n1, names, byName, more)
	n1, names = total(map[string]num{})
	fmt.Println(n1, names[0], spread(1, 2, 3), spread(), gather(more), gather(nil))

	out, marks := feed(make(chan num, 1), func(n num) num { return n * 10 }, entry{7, [2]num{8, 9}})
	fmt.Println(<-out, marks)
}
