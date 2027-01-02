package main

import "fmt"

func f[T ~float64 | ~float32](x T) T { return x + T(1+0i) }
func g[T ~int](x T) T                { return x + T(2+0i) + T('a') + T(3.0) }
func h[T ~complex128](x T) T         { return x + T(1) + T('a') + T(2i) }

type F float32

func narrow[T ~complex64](x T) T { return x*T(2) + T(0.1) + T('a') + T(1<<24+1) }

func main() {
	fmt.Println(narrow(complex64(1i)))
	fmt.Println(f(1.5), f(F(2)), f(float32(0.5)), g(1), h(1i), float64(3+0i), int('b'+0i))
	var x float32 = 1 + 0i
	fmt.Println(x)
}
