package main

import "fmt"

const Pi = 3.14159

const Limit = 10

func isEven(n int) bool { return n%2 == 0 }

func evenUnsigned(n uint) bool { return n%2 == 0 }

func between(n int) bool { return n >= 1 && n <= 10 }

func outside(n int) bool { return n < 1 || n > 10 }

func roundUp(a, b uint) uint { return (a + b - 1) / b }

func difference(a, b uint) uint {
	if a > b {
		return a - b
	}
	return b - a
}

func clamp(n, low, high int) int {
	if n < low {
		return low
	} else if n > high {
		return high
	}
	return n
}

func gcd(a, b int) int {
	for b != 0 {
		a, b = b, a%b
	}
	return a
}

func gcdUnsigned(a, b uint32) uint32 {
	for b != 0 {
		t := b
		b = a % b
		a = t
	}
	return a
}

func collatz(n int) int {
	steps := 0
	for n != 1 {
		if n%2 == 0 {
			n /= 2
		} else {
			n = 3*n + 1
		}
		steps++
	}
	return steps
}

func power(base, exponent int) int {
	result := 1
	for i := 0; i < exponent; i++ {
		result *= base
	}
	return result
}

func area(r float64) float64 { return 3.14 * r * r }

func celsius(f float64) float64 { return (f - 32) * 5 / 9 }

func main() {
	fmt.Println(isEven(4), evenUnsigned(5), between(3), outside(3))
	fmt.Println(roundUp(7, 2), difference(3, 9), clamp(12, 0, 10))
	fmt.Println(gcd(48, 18), gcdUnsigned(48, 18), collatz(27), power(2, 10))
	fmt.Println(area(1) > 3, celsius(212) == 100, Pi > 3, Limit)
	n := 5
	n = n + 0
	n = n * 1
	n = n * 0
	n = -n
	n = - -n
	var small uint8 = 200
	if small >= 0 {
		fmt.Println("never negative")
	}
	if small > 0 {
		small--
	}
	total := uint64(small)
	total = uint64(total) + uint64(n)
	mask := 0xFF & 0x0f
	fmt.Println(n, small, total, mask, 1_000_000, 0x1F, 010, 1<<4|1, 2+3*4<<1)
	x, y := 1, 2
	x, y = y, x
	t := x
	x = y
	y = t
	x = y
	y = x
	fmt.Println(x, y, x+1 <= y, x >= y+1, !(x == y), !(x < y))
	fmt.Println(float32(1.5) > 1, float64(int32(n)) > 1, 0.1+0.2 > 0.3)
}
