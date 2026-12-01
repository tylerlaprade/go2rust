package main

import "fmt"

func report() {
	type Celsius float64
	var t Celsius = 21.5
	var y any = t
	z := y
	fmt.Printf("%.1f %T %v\n", t, y, z)
	// v is a name the generated helpers bind, so the hoisted type is
	// renamed.
	type v int
	var boxed any = v(7)
	fmt.Printf("%v %T\n", boxed, boxed)
}
