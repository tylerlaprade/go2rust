package main

import "fmt"

// A typed var takes the scalar a call returns, as x := f() does:
// var x int = f() puts it in the variable's cell.

type Celsius float64

func f() int { return 1 }

func g() (int, string) { return 2, "two" }

func temp() Celsius { return 21.5 }

func name() string { return "n" }

func ok() bool { return true }

func main() {
	var x int = f()
	x++
	var s string = name()
	var b bool = ok()
	var c Celsius = temp()
	var fl float64 = float64(f()) + 0.5
	var y, z int = f(), f() + 1
	var p, q = g()
	var any1 any = f()
	fmt.Println(x, s, b, c, fl, y, z, p, q, any1)
	func() {
		x += 10
	}()
	fmt.Println(x)
}
