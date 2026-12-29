package main

import (
	"errors"
	"fmt"
)

type id = int

type pair[A, B any] struct {
	first  A
	second B
}

func pairOf[A, B any](first A, second B) *pair[A, B] {
	return &pair[A, B]{first, second}
}

var errOdd = errors.New("odd")

func half(n id) (id, error) {
	if n%2 != 0 {
		return 0, errOdd
	}
	return n / 2, nil
}

func show(n id, err error) {
	fmt.Println(n, err)
}

func sum(numbers ...id) (total id) {
	defer func() { total *= 10 }()
	for _, n := range numbers {
		total += n
	}
	return total
}

func compose(f, g func(id) id) func(id) id {
	return func(n id) id { return f(g(n)) }
}

func double(n id) id { return n * 2 }

func main() {
	show(half(8))
	show(half(7))
	_, err := half(3)
	fmt.Println(err == errOdd)

	a, b := 1, 2
	a, b = b, a
	fmt.Println(a, b, sum(), sum(a, b), sum([]id{1, 2, 3}...))

	next := func(n id) id { return n + 1 }
	fmt.Println(compose(double, next)(3), compose(next, double)(3))

	p := pairOf("age", 30)
	p.second++
	fmt.Println(p.first, p.second, *p)
}
