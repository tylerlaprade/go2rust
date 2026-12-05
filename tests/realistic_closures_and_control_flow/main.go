package main

import (
	"errors"
	"fmt"
	"sort"
	"strings"
)

type Op func(a, b int) (int, error)

var errDivZero = errors.New("division by zero")

type Calc struct {
	ops     map[string]Op
	history []string
	memo    map[int]int
}

func NewCalc() *Calc {
	c := &Calc{ops: map[string]Op{}, memo: map[int]int{}}
	c.ops["+"] = func(a, b int) (int, error) { return a + b, nil }
	c.ops["-"] = func(a, b int) (int, error) { return a - b, nil }
	c.ops["*"] = func(a, b int) (int, error) { return a * b, nil }
	c.ops["/"] = func(a, b int) (int, error) {
		if b == 0 {
			return 0, errDivZero
		}
		return a / b, nil
	}
	return c
}

func (c *Calc) Apply(op string, a, b int) (r int, err error) {
	defer func() {
		status := "ok"
		if err != nil {
			status = err.Error()
		}
		c.history = append(c.history, fmt.Sprintf("%d%s%d=%d(%s)", a, op, b, r, status))
	}()
	f, ok := c.ops[op]
	if !ok {
		return 0, fmt.Errorf("unknown op %q", op)
	}
	return f(a, b)
}

func (c *Calc) Fib(n int) int {
	if n < 2 {
		return n
	}
	if v, ok := c.memo[n]; ok {
		return v
	}
	v := c.Fib(n-1) + c.Fib(n-2)
	c.memo[n] = v
	return v
}

func counter() (func() int, func()) {
	n := 0
	return func() int { n++; return n }, func() { n = 0 }
}

func grade(score int) string {
	switch {
	case score >= 90:
		return "A"
	case score >= 80:
		return "B"
	case score >= 70:
		fallthrough
	case score >= 65:
		return "C"
	default:
		return "F"
	}
}

func main() {
	c := NewCalc()
	for _, e := range []struct {
		op   string
		a, b int
	}{{"+", 2, 3}, {"/", 7, 0}, {"*", 4, 5}, {"%", 1, 1}, {"/", 9, 2}} {
		r, err := c.Apply(e.op, e.a, e.b)
		if errors.Is(err, errDivZero) {
			fmt.Println("div zero caught")
			continue
		}
		fmt.Println(r, err)
	}
	fmt.Println(strings.Join(c.history, " | "))
	fmt.Println(c.Fib(50), len(c.memo))

	var funcs []func() int
	for i := 0; i < 3; i++ {
		funcs = append(funcs, func() int { return i * i })
	}
	for _, f := range funcs {
		fmt.Print(f(), " ")
	}
	fmt.Println()

	next, reset := counter()
	next()
	next()
	fmt.Println(next())
	reset()
	fmt.Println(next())

	apply := c.Apply
	r, _ := apply("-", 10, 4)
	fmt.Println(r, len(c.history))

	var defers []string
	func() {
		for i := 0; i < 3; i++ {
			defer func() { defers = append(defers, fmt.Sprint("d", i)) }()
		}
	}()
	fmt.Println(defers)

	matrix := [][]int{{1, 2, 3}, {4, -5, 6}, {7, 8, 9}}
	found := [2]int{-1, -1}
outer:
	for i, row := range matrix {
		for j, v := range row {
			if v < 0 {
				found = [2]int{i, j}
				break outer
			}
			if v%2 == 0 {
				continue outer
			}
		}
	}
	fmt.Println(found)

	scores := map[string]int{"ann": 93, "ben": 71, "cat": 66, "dan": 40, "eve": 85}
	names := make([]string, 0)
	for n := range scores {
		names = append(names, n)
	}
	sort.Strings(names)
	for _, n := range names {
		fmt.Printf("%s:%s ", n, grade(scores[n]))
	}
	fmt.Println()
}
