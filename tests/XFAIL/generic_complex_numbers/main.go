// A type parameter whose constraint has complex numbers among its
// numbers does arithmetic and converts, without order (Go's
// test/typeparam/issue47258.go and issue50193.go).
package main

import "fmt"

type Number interface {
	~int | ~int32 | ~float64 | ~complex64 | ~complex128
}

type Complex interface {
	~complex64 | ~complex128
}

type Phase complex128

func inc[T Number](x T) T {
	x++
	return x
}

func sum[T Number](xs ...T) T {
	var s T
	for _, x := range xs {
		s += x
	}
	return s
}

func calc[T Number](a, b T) (T, T, T, T) {
	return a - b, a * b, a / b, -a
}

func rotate[T Complex](x T) T {
	return x * T(1i)
}

func fromFloat[T Complex](f float64) T {
	return T(complex(f, -f))
}

func main() {
	fmt.Println(inc(1), inc(2.5), inc(complex64(1+2i)), inc(Phase(3i)))
	fmt.Println(sum(1+1i, 2-3i, 0.5i), sum[int32](1, 2, 3))
	fmt.Println(calc(3+4i, 1-2i))
	fmt.Println(calc(complex64(1), complex64(0)))
	fmt.Println(calc(7, 2))
	fmt.Println(rotate(Phase(2)), rotate(complex64(1+1i)))
	fmt.Println(fromFloat[complex64](1.5), fromFloat[Phase](-2))
	fmt.Printf("%T %v\n", rotate(Phase(1)), Phase(1) == rotate(rotate(rotate(rotate(Phase(1))))))
}
