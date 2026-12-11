// gc evaluates a statement's calls, and a few other operations, as they
// come, and reads its other operands after them. Each line shows whether
// an operand read before set() sees set()'s changes: the early ones
// don't.
package main

import "fmt"

type pt struct{ x, y int }

func (p pt) get() int { return p.x }

var (
	s    = []int{1, 2}
	str  = "a"
	m    = map[string]int{"a": 1}
	m2   = map[string]int{"a": 1}
	n    = 1
	f    = 1.5
	c    = complex(1, 2)
	c64  complex64
	i8   int8
	p    = &pt{1, 1}
	st   = pt{1, 1}
	ifc  any
	pifc any
	flag = true
	b    = []byte("a")
	arr  = [2]int{1, 2}
	one  = [1]int{1}
	r    = []rune("a")
)

func set() int {
	s = []int{9, 9, 9}
	str = "bbb"
	m = map[string]int{"a": 5}
	m2["a"] = 7
	n = 4
	f = 2.5
	c = complex(3, 4)
	c64 = 4
	i8 = 4
	p.x = 8
	st = pt{4, 4}
	ifc = 2
	pifc = &pt{4, 4}
	flag = false
	b[0] = 'z'
	arr[0] = 9
	one = [1]int{4}
	r = []rune("bbb")
	return 0
}

func reset() {
	s = []int{1, 2}
	str = "a"
	m = map[string]int{"a": 1}
	m2 = map[string]int{"a": 1}
	n = 1
	f = 1.5
	c = complex(1, 2)
	c64 = 1
	i8 = 1
	p = &pt{1, 1}
	st = pt{1, 1}
	ifc = 1
	pifc = &pt{1, 1}
	flag = true
	b = []byte("a")
	arr = [2]int{1, 2}
	one = [1]int{1}
	r = []rune("a")
}

func ret() (int, int) { return n, set() }

func pr(xs ...any) { fmt.Println(xs...) }

func main() {
	// Early: builtins, slicing, conversions to bytes, assertions to
	// non-pointers, && and ||.
	reset()
	fmt.Println("len", len(s), set())
	reset()
	fmt.Println("cap", cap(s), set())
	reset()
	fmt.Println("lenstr", len(str), set())
	reset()
	fmt.Println("min max", min(n, 9), max(n, 0), set())
	reset()
	fmt.Println("append", append([]int{}, n), set())
	reset()
	fmt.Println("real complex", real(c), complex(f, 0), set())
	reset()
	fmt.Println("bytes runes", []byte(str), []rune(str), set())
	reset()
	fmt.Println("slice", s[:1], set())
	reset()
	fmt.Println("assert", ifc.(int), set())
	reset()
	fmt.Println("andand", flag && true, set())

	// Early: converted to an interface by address (bool, small and
	// wide values that are not variables).
	reset()
	fmt.Println("not cmp", !flag, n == 1, set())
	reset()
	fmt.Println("int8 complex64", i8+0, c64+0, set())
	reset()
	fmt.Println("struct literal", pt{n, n}, set())
	reset()
	var e1, e2 any = n == 1, set()
	fmt.Println("interface vars", e1, e2)

	// Late: variables, indexes, fields, arithmetic, conversions.
	reset()
	fmt.Println("string concat", string(b), str+"!", set())
	reset()
	fmt.Println("map index", m2["a"], m["a"], set())
	reset()
	fmt.Println("index field", s[0], arr[0], p.x, set())
	reset()
	fmt.Println("add div conv", n+1, n/1, float64(n), set())
	reset()
	fmt.Println("int8 struct var", i8, st, st.x, set())
	reset()
	fmt.Println("one-element array", [1]int{n}, one, set())
	reset()
	fmt.Println("pointer assertion", pifc.(*pt).x, set())
	reset()
	fmt.Println("runes to string", string(r), set())
	reset()
	fmt.Println("nested", fmt.Sprint(n, set()), fmt.Sprint(n))

	// Statements: assignments, returns, sends, go and defer.
	reset()
	x := n + set()
	y := len(s) + set()
	fmt.Println("define", x, y)
	reset()
	a1, a2 := ret()
	fmt.Println("return", a1, a2)
	reset()
	var v1, v2 int
	v1, v2 = n, set()
	fmt.Println("assign", v1, v2)
	reset()
	s[0] = set()
	fmt.Println("slice place", s)
	reset()
	n += set()
	fmt.Println("op assign", n)
	reset()
	ch := make(chan int, 1)
	ch <- n + set()
	fmt.Println("send", <-ch)
	reset()
	func() { defer pr("defer", n, n+0, set()) }()
	reset()
	done := make(chan bool)
	go func(a, b int) { fmt.Println("go", a, b); done <- true }(n, set())
	<-done
	reset()
	if n+set() == 4 {
		fmt.Println("if late")
	}
	reset()
	switch n + set() {
	case 4:
		fmt.Println("switch late")
	}

	// A map literal's entries are each evaluated in turn.
	reset()
	ml := map[string]int{"a": n, "b": set(), "c": n}
	fmt.Println("map literal", ml)
	reset()
	sl := []int{n, set(), n}
	fmt.Println("slice literal", sl)

	// A map key is early when the map's runtime call takes it by
	// address: not for string, integer or pointer keys.
	reset()
	mb := map[bool]int{true: 1, false: 2}
	mi := map[int]int{1: 10, 4: 40}
	mp := map[pt]int{{1, 1}: 3, {4, 4}: 4}
	mf := map[float64]int{1: 6, 4: 7}
	fmt.Println("map keys", mb[n == 1], mi[n+0], mp[pt{n, n}], mf[float64(n)], set())
	reset()
	mb2, mi2 := map[bool]int{}, map[int]int{}
	_, mb2[n == 1], mi2[n+0] = set(), 1, 1
	fmt.Println("map key places", mb2, mi2)

	// An element of a literal is read late, as a variable's is.
	reset()
	fmt.Println("literal elements", [1]int{n}[0], struct{ K int }{n}.K, pt{n, n}.x, []int{n}[0], set())

	// A local a closure changes is read late; an addressed one too.
	q := 1
	q2 := &q
	fmt.Println("addressed local", q, func() int { *q2 = 7; return 0 }())
	w := 1
	fmt.Println("captured local", w, func() int { w = 3; return 0 }())
}
