// A function that returns an interface variable returns a copy of its value:
// a parameter, a type switch variable, a range variable and a variable a
// closure holds all outlive the call, and the caller's variable is its own.
package main

import (
	"fmt"
	"sync"
)

type Value interface{ String() string }

type Num float64
type Str string
type List []Value

func (n Num) String() string  { return fmt.Sprint(float64(n)) }
func (s Str) String() string  { return string(s) }
func (l List) String() string { return fmt.Sprint([]Value(l)) }

func id(v Value) (Value, error) { return v, nil }
func id1(v Value) Value         { return v }

func eval(v Value) (Value, error) {
	switch x := v.(type) {
	case Num, Str:
		return x, nil
	case List:
		var last Value = Str("empty")
		var err error
		for _, e := range x {
			if last, err = eval(e); err != nil {
				return nil, err
			}
		}
		return last, nil
	}
	return nil, fmt.Errorf("cannot eval %T", v)
}

func norm(v Value) Value {
	switch x := v.(type) {
	case Num, Str:
		x = Str("normalized " + x.String())
		return x
	default:
		return x
	}
}

func pick(a, b Value, first bool) Value {
	if first {
		return a
	}
	return b
}

func pair() (Value, func() Value) {
	v := Value(Num(5))
	return v, func() Value { return v }
}

func main() {
	l := List{Num(1), Num(2), Num(3)}
	var last Value
	var err error
	last, err = id(l[0])
	fmt.Println(l, last, err)
	for _, e := range l {
		last, err = id(e)
	}
	fmt.Println(l, last)

	v := Value(Num(7))
	x, _ := id(v)
	x = Num(9)
	y := id1(v)
	y = Num(10)
	fmt.Println(v, x, y)

	prog := List{Num(1), List{Str("a"), Num(2)}, Str("b")}
	for i := 0; i < 3; i++ {
		r, err := eval(prog)
		fmt.Println(i, r, err, prog)
	}

	w := norm(v)
	fmt.Println(v, w)
	var p Value
	p = pick(v, w, true)
	p = Num(2)
	fmt.Println(v, p)
	var q Value
	var get func() Value
	q, get = pair()
	fmt.Println(q, get())

	var wg sync.WaitGroup
	results := make([]Value, 3)
	for i := range 3 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			r, _ := eval(prog)
			results[i] = r
		}()
	}
	wg.Wait()
	fmt.Println(results, prog)
}
