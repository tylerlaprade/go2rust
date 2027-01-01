package main

import "fmt"

const part float32 = 0.2

type scale struct {
	by   float32
	much float64
}

func half(x float32) float32 { return x * 0.5 }

func same[T any](x T) T { return x }

func pick(n int) (float32, float64) {
	if n > 2 {
		return 0.25, -1.5
	}
	return 2 * part, 3
}

func main() {
	var a float32 = 0.1
	b := float32(0.3)
	c := 0.3
	s := scale{0.7, 0.7}
	s.by += 0.1
	s.much = -0.5 * s.much
	l := []float32{0.1, 0.2}
	l = append(l, 0.3)
	m := map[string]float32{"a": 0.1}
	m["b"] = 0.2
	x, y := pick(len(l))
	z, w := float32(0.1), 0.1
	fmt.Println(a < 0.1, a == 0.1, a+b == 0.4, half(0.3) == 0.15, same(float32(0.1)) == 0.1, same(0.1) == 0.1)
	fmt.Println(c+0.1 == 0.4, s.by == 0.8, s.much == -0.35, l[2] == b, m["b"] == 0.2, x == 0.25, y < -1, z == a, w > 0.1)
	fmt.Println(1/a > 9.9, 1-a == 0.9, -a == -0.1, (a+0.5)*2 > 1.1)
	switch {
	case a > 0.05:
		fmt.Println("big")
	}
}
