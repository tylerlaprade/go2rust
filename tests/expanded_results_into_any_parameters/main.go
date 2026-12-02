package main

import "fmt"

// One call's results passed as the arguments of a call whose parameters
// are interfaces are boxed, through a declared function and a function
// value.

type R struct{ n int }

func pair() (int, int) { return 3, 4 }

func nilPointer() (*int, int) { return nil, 4 }

func pointer() (*R, int) { return &R{5}, 6 }

func slice() ([]int, int) { return []int{7, 8}, 9 }

type Values []int

type Counts map[string]int

func nilValues() (Values, int) { return nil, 10 }

func nilCounts() (Counts, int) { return nil, 11 }

func nilAnys() ([]any, int) { return nil, 12 }

func anys() ([]any, int) { return []any{1, "a"}, 13 }

func show(a any, b int) { fmt.Println(a, b) }

// describe asserts the dynamic type, which a pointer result keeps.
func describe(a any, b int) {
	switch v := a.(type) {
	case *int:
		fmt.Println("*int", v == nil, b)
	case *R:
		fmt.Println("*R", v.n, b)
	case []int:
		fmt.Println("[]int", v, b)
	case Values:
		fmt.Println("Values", v == nil, b)
	case []any:
		fmt.Println("[]any", len(v), b)
	default:
		fmt.Println("other", b)
	}
}

func main() {
	show(pair())
	f := func(a any, b int) { fmt.Println("f", a, b) }
	f(pair())
	g := func(a, b any) { fmt.Println("g", a, b) }
	g(pair())

	describe(nilPointer())
	describe(pointer())
	describe(slice())
	show(nilValues())
	show(nilCounts())
	show(nilAnys())
	show(anys())
	describe(nilValues())
	describe(nilAnys())
	describe(anys())
	d := describe
	d(nilPointer())
	d(pointer())
}
