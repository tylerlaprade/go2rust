package main

import "fmt"

// A comma-ok assertion to a pointer to a basic type yields a nil *int, and
// so on, when it fails; Rust names those pointees i64, String and f64.

type Celsius float64

func main() {
	// A goroutine makes every variable a locked one.
	done := make(chan string, 1)
	go func() { done <- "started" }()
	fmt.Println(<-done)

	n, s, f, b := 4, "x", 2.5, true
	var by byte = 7
	var r rune = 'q'
	c := Celsius(10)
	vals := []any{&n, &s, &f, &b, &by, &r, &c, n}
	for _, v := range vals {
		pi, okI := v.(*int)
		ps, okS := v.(*string)
		pf, okF := v.(*float64)
		pb, okB := v.(*bool)
		pby, okBy := v.(*byte)
		pr, okR := v.(*rune)
		pc, okC := v.(*Celsius)
		switch {
		case okI:
			*pi += 1
			fmt.Println("int", *pi)
		case okS:
			*ps += "y"
			fmt.Println("string", *ps)
		case okF:
			fmt.Println("float64", *pf)
		case okB:
			fmt.Println("bool", *pb)
		case okBy:
			fmt.Println("byte", *pby)
		case okR:
			fmt.Println("rune", string(*pr))
		case okC:
			fmt.Println("celsius", float64(*pc))
		default:
			fmt.Println("none", pi == nil, ps == nil, pf == nil)
		}
	}
	fmt.Println(n, s)
}
