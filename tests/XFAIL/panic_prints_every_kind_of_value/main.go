// What a program prints when nothing recovers its panic, for values of
// every kind: predeclared and defined types, pointers and structs. The
// program runs itself once for each and prints how that run ended, with
// addresses replaced.
package main

import (
	"fmt"
	"os"
	"os/exec"
	"regexp"
	"strconv"
	"strings"
	"sync"
	"unsafe"
)

type (
	Bool        bool
	Int         int
	Int8        int8
	Int16       int16
	Int32       int32
	Int64       int64
	Uint        uint
	Uint8       uint8
	Uint16      uint16
	Uint32      uint32
	Uint64      uint64
	Uptr        uintptr
	F32         float32
	F64         float64
	C64         complex64
	C128        complex128
	Str         string
	Slice       []int
	Array       [2]int
	One         [1]int
	Map         map[string]int
	Chan        chan int
	Func        func()
	Ptr         *int
	UPtr        unsafe.Pointer
	Point       struct{ X, Y int }
	Empty       struct{}
	Wrap        struct{ P *int }
	Gen[T any]  struct{ V T }
	GInt[T any] int
	Nested      Int
)

func values() []any {
	n := 7
	return []any{
		Bool(true), Int(-3), Int8(-8), Int16(-16), Int32(-32), Int64(-64),
		Uint(3), Uint8(8), Uint16(16), Uint32(32), Uint64(1 << 63), Uptr(99),
		F32(1.5), F64(-2.25e100), C64(1 + 2i), C128(-1.5 - 2i),
		Str("plain"), Str("two\nlines"), Str("quote\" and \xff byte"), Str(""),
		true, -3, int8(-8), int16(-16), 'x', int64(-64), uint(3), uint8(8), uint16(16), uint32(32), uint64(64), uintptr(99),
		float32(0.1), 1e21, complex64(1 + 2i), 1 + 2i, "plain", "two\nlines", "raw \xff byte",
		Slice{1}, Array{1, 2}, One{1}, Map{"a": 1}, Chan(make(chan int)), Func(func() {}), Ptr(&n), UPtr(&n),
		Point{1, 2}, &Point{1, 2}, Empty{}, &Empty{}, Wrap{&n}, Gen[int]{1}, Gen[Point]{}, GInt[string](4), Nested(6),
		[]int{1}, [2]int{1, 2}, map[string]int{}, make(chan int), func() {}, &n, unsafe.Pointer(&n), struct{ A int }{1},
		Slice(nil), Map(nil), Chan(nil), Func(nil), Ptr(nil), (*Point)(nil), (*int)(nil), UPtr(nil),
		F64(0), F32(3.4e38), Uint8(0), Int32('a'),
	}
}

var address = regexp.MustCompile(`0x[0-9a-f]+`)

func ending(self, kind string, i int) string {
	out, err := exec.Command(self, kind, strconv.Itoa(i)).CombinedOutput()
	text, _, _ := strings.Cut(string(out), "\ngoroutine ")
	text = address.ReplaceAllStringFunc(text, func(s string) string {
		if s == "0x0" {
			return s
		}
		return "ADDRESS"
	})
	return fmt.Sprintf("%s %d: %q %v", kind, i, text, err)
}

func printEndings(self, kind string, n int) {
	endings := make([]string, n)
	next := make(chan int)
	var workers sync.WaitGroup
	for range 4 {
		workers.Go(func() {
			for i := range next {
				endings[i] = ending(self, kind, i)
			}
		})
	}
	for i := range n {
		next <- i
	}
	close(next)
	workers.Wait()
	fmt.Println(strings.Join(endings, "\n"))
}

func main() {
	if len(os.Args) == 3 {
		i, _ := strconv.Atoi(os.Args[2])
		panic(values()[i])
	}
	self, err := os.Executable()
	if err != nil {
		panic(err)
	}
	printEndings(self, "value", len(values()))
}
