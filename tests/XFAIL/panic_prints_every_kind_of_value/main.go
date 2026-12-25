// What a program prints when nothing recovers its panic, for values of
// every kind: predeclared and defined types, types with Error and String
// methods, pointers, structs, and panics raised while panicking. The
// program runs itself once for each and prints how that run ended, with
// addresses replaced.
package main

import (
	"errors"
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

type ErrInt int

func (e ErrInt) Error() string { return "errint " + strconv.Itoa(int(e)) }

type StrInt int

func (e StrInt) String() string { return "strint " + strconv.Itoa(int(e)) }

type Both string

func (Both) Error() string  { return "from Error" }
func (Both) String() string { return "from String" }

type PtrErr struct{ N int }

func (p *PtrErr) Error() string { return "ptrerr " + strconv.Itoa(p.N) }

type PtrStr struct{ N int }

func (p *PtrStr) String() string { return "ptrstr " + strconv.Itoa(p.N) }

type ValErr struct{ N int }

func (p ValErr) Error() string { return "valerr\nsecond " + strconv.Itoa(p.N) }

type ErrPtrInt int

func (e *ErrPtrInt) Error() string { return "errptrint" }

type Embeds struct{ ErrInt }
type EmbedsIface struct{ error }
type WrongError int

func (WrongError) Error() int { return 1 }

type WrongString int

func (WrongString) String(x int) string { return "no" }

type GoStr int

func (GoStr) GoString() string { return "gostring" }

type Alias = Int

type Panics int

func (Panics) Error() string { panic("inside") }

type PanicsInt int

func (PanicsInt) String() string { panic(Int(4)) }

type Celsius float64
type Name string
type Hold struct{ P *int }
type HoldMap struct{ M map[string]int }
type Fail int

func (f Fail) Error() string { return "fail\n" + strconv.Itoa(int(f)) }

type Deep struct{ In Hold }

func raise[T any](v T) { panic(v) }

type Shape interface{ Area() int }
type Sq int

func (s Sq) Area() int { return int(s) }

func values() []any {
	n := 7
	type Local int
	type LocalStruct struct{ A string }
	ei := ErrPtrInt(3)
	i := Int(5)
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
		ErrInt(1), StrInt(2), Both("b"), &PtrErr{3}, PtrErr{3}, &PtrStr{4}, PtrStr{4}, ValErr{5}, &ValErr{6},
		ei, &ei, Embeds{9}, &Embeds{9}, EmbedsIface{errors.New("inner")}, WrongError(1), WrongString(1), GoStr(1), Alias(8),
		errors.New("plain error"), fmt.Errorf("wrapped: %w", errors.New("x")), Local(2), LocalStruct{"a"}, &LocalStruct{"a"},
		&i, new(any), []any{Int(1)}, Panics(1), PanicsInt(1), nil, (*ValErr)(nil),
		F64(0), F32(3.4e38), Uint8(0), Int32('a'),
	}
}

var one = 1

var cases = []func(){
	func() { panic(Hold{}) },
	func() { panic(HoldMap{}) },
	func() { panic([1]*int{}) },
	func() { panic(Deep{}) },
	func() { panic([0]int{}) },
	func() { defer func() { panic(Name("second")) }(); panic(Celsius(1.5)) },
	func() { defer func() { panic(Name("a\nb")) }(); defer func() { recover() }(); panic(Celsius(1.5)) },
	func() { defer func() { r := recover(); panic(r) }(); panic(Celsius(2)) },
	func() { defer func() { r := recover(); panic(fmt.Sprint(r)) }(); panic(Name("x")) },
	func() { defer func() { recover(); panic(Fail(2)) }(); panic(Fail(1)) },
	func() { raise(Celsius(3)) },
	func() { raise("text") },
	func() { raise(int8(3)) },
	func() { var s Shape = Sq(4); panic(s) },
	func() { var e error = Fail(4); panic(e) },
	func() { var e error; panic(e) },
	func() { done := make(chan int); go func() { panic(Name("in goroutine")) }(); <-done },
	func() { var m map[Name]int; m["a"] = 1 },
	func() { var a any = Celsius(1); _ = a.(Name) },
	func() { var a []int; i := 5; _ = a[i] },
	func() { m := map[any]int{}; m[[]int{1}] = 1 },
	func() { z := 0; _ = 1 / z },
	func() { panic(errors.Join(errors.New("one"), errors.New("two"))) },
	func() { panic(Name("tab\tnul\x00bell\a")) },
	func() { panic(string([]byte{0xff, '\n', 0xfe})) },
	func() { panic(Fail(-1).Error) },
	func() { panic(os.ErrNotExist) },
	func() { panic(error(nil)) },
	func() { type T = struct{ A, B int }; panic(T{}) },
	func() { panic(fmt.Stringer(nil)) },
	func() {
		defer func() { defer func() { panic(Name("third")) }(); panic(Name("second")) }()
		panic(Name("first"))
	},
	func() { defer func() { recover(); panic(Hold{&one}) }(); panic(Hold{&one}) },
	func() { println(any(Hold{}), any(Deep{}), any(one), Shape(Sq(1))); os.Exit(0) },
	func() { panic(struct{ A, B struct{} }{}) },
	func() {
		panic(struct {
			E struct{}
			P *int
		}{})
	},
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
		if os.Args[1] == "value" {
			panic(values()[i])
		}
		cases[i]()
		return
	}
	self, err := os.Executable()
	if err != nil {
		panic(err)
	}
	printEndings(self, "value", len(values()))
	printEndings(self, "case", len(cases))
}
