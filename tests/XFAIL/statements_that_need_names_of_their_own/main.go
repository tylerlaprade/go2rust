package main

import (
	"errors"
	"fmt"
	"strings"
)

type counter struct {
	n    int
	seen []string
}

func (c *counter) add(by int) int { c.n += by; return c.n }

func (c counter) show(label string) { fmt.Println(label, c.n, c.seen) }

type shower interface{ show(label string) }

func two() (int, string) { return 2, "two" }

func three(a int, b string, c ...any) (int, error) {
	fmt.Println(a, b, c)
	return a + 1, errors.New(b)
}

func pass(a int, b string) { fmt.Println("pass", a, b) }

func widened() (any, any) {
	return two()
}

// Go's variables have the names the translator gives its own.
func crowded(r_, r1, v1, v2, f1 int) (tag1 int) {
	arg1, value, by, old, ch1, x1, p1, got1 := 10, 20, 30, 40, 50, 60, 70, 80
	r2, v3, v4, t1, t2, arg2, a1_, case1 := 1, 2, 3, 4, 5, 6, 7, 8
	c := &counter{}
	defer c.show("deferred before")
	defer pass(two())
	defer func(r_ int) { fmt.Println("literal", r_, r1, tag1) }(r_ + 1)
	var s shower = c
	defer s.show("through an interface")
	add := c.add
	add(5)
	c.n, value = value, c.n
	pass(two())
	counts := map[string]int{"a": 1}
	counts["a"] += c.add(1) * 2
	counts[strings.ToUpper("b")]++
	var wide [2]any
	wide[0], wide[1] = two()
	switch v1 += 1; v1 {
	case r1, 2:
		tag1 = 2
	default:
		v1 := "inner"
		tag1 = len(v1)
	}
	switch {
	default:
		v1, r_ := 1000, 2000
		tag1 += v1 + r_
	}
	if v2 = v1 * 2; v2 > 3 {
		v2--
	}
	switch x := any(v2).(type) {
	case int:
		x1 += x
	case string:
		x1 = len(x)
	}
	for r1 = 0; r1 < 3; r1++ {
		r1 := r1 * 10
		f1 += r1
	}
	for r1 < 6 {
		r1++
	}
	done := make(chan int, 1)
	go func(got1 int) { done <- got1 * 2 }(got1)
	select {
	case got1 = <-done:
		got1++
	}
	done <- 1
	close(done)
	for range done {
		ch1 := got1
		p1 += ch1
	}
	fmt.Println(r_, r1, v1, v2, f1, tag1, arg1, value, by, old, ch1, x1, p1, got1, c.n, counts, wide)
	fmt.Println(r2, v3, v4, t1, t2, arg2, a1_, case1)
	return tag1 + r_
}

func (c counter) closures(times int) (total int) {
	for c := range times {
		defer func() { total += c }()
	}
	defer func() { total += c.n }()
	{
		c := "shadow"
		defer func() { total += len(c) }()
	}
	func() { c.seen = append(c.seen, "x"); total++ }()
	for i := range 2 {
		func() { total += c.n + i }()
	}
	return total * 100
}

func numbers(yield func(int) bool) {
	for i := 0; ; i++ {
		if !yield(i) {
			return
		}
	}
}

func searched(limit int) (int, string) {
	for n := range numbers {
		switch {
		case n == 1:
			continue
		case n*n > limit:
			return two()
		}
		if n > 5 {
			break
		}
	}
	return three2(limit)
}

func three2(n int) (int, string) { return n, "none" }

func jumped(n int) (s string) {
	i := 0
again:
	s += fmt.Sprint(i)
	if i++; i < n {
		goto again
	}
	switch i {
	case 3:
		s += "!"
		fallthrough
	case 4:
		i, s := 0, "hidden"
		_, _ = i, s
	default:
		s += "?"
	}
	return s
}

func sideways(items []string, picked *[3]int) {
	at := 0
	next := func() int { at++; return at - 1 }
	items[next()], items[next()] = items[next()], "last"
	picked[next()%3] += next()
	picked[next()%3]--
	*picked, items = [3]int{picked[2], picked[1], picked[0]}, items[1:]
	fmt.Println(at, items, *picked)
}

func endless() int {
	n := 0
	for {
		if n++; n > 3 {
			return n
		}
	}
}

func main() {
	fmt.Println(crowded(1, 2, 3, 4, 5))
	fmt.Println(counter{n: 7}.closures(3))
	fmt.Println(widened())
	fmt.Println(searched(3))
	fmt.Println(searched(1000))
	fmt.Println(jumped(3), jumped(4), jumped(1))
	sideways([]string{"a", "b", "c", "d"}, &[3]int{1, 2, 3})
	fmt.Println(endless())
	fmt.Println(three(two()))
	_, err := three(two())
	fmt.Println(err)
	defer func() { fmt.Println("recovered", recover()) }()
	var s shower
	r1 := "kept"
	defer func() { fmt.Println(r1) }()
	defer s.show("never")
}
