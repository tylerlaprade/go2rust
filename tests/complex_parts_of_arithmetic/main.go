package main

import (
	"fmt"
	"math/cmplx"
)

// real and imag of complex arithmetic, real(c*c) and imag(-c), take the
// part of the value the arithmetic gives. They read it as a variable's cell
// and did not build.

func mandelbrot(c complex128, limit int) int {
	z := complex(0, 0)
	for i := 0; i < limit; i++ {
		z = z*z + c
		if real(z)*real(z)+imag(z)*imag(z) > 4 {
			return i
		}
	}
	return limit
}

func main() {
	c := complex(3, 4)
	fmt.Println(real(c*c), imag(c*c), real(-c), imag(+c), real(c+1i), imag(c*1i))
	fmt.Println(cmplx.Abs(c), c*complex(0, 1), real(cmplx.Conj(c)), imag(cmplx.Conj(c)))
	for y := 1.0; y >= -1.0; y -= 0.5 {
		line := ""
		for x := -2.0; x <= 0.5; x += 0.25 {
			if mandelbrot(complex(x, y), 30) == 30 {
				line += "*"
			} else {
				line += "."
			}
		}
		fmt.Println(line)
	}
	var f complex64 = 1.5 - 2i
	fmt.Println(real(f*f), imag(f*f))
}
