package main

import "fmt"

func rotate(x, y int) {
	point := complex(float64(x), float64(y))
	turned := point * 1i
	fmt.Println(real(turned), imag(turned), x*x+y*y)
}

func main() {
	rotate(3, 4)
	rotate(-5, 2)
}
