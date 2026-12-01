// A defined type over a basic type, declared in a function, converts,
// computes, compares and prints as one declared at package level does, here
// with a goroutine computing with one too.
package main

import "fmt"

func main() {
	type Celsius float64
	type Name string
	type Count int
	type Flag bool

	var c Celsius = 21.5
	f := float64(c)*9/5 + 32
	warmer := c + 3
	fmt.Println(c, f, warmer, warmer > c)
	fmt.Printf("%.1f %v %T\n", c, warmer, c)

	n := Name("ada")
	upper := Name(string(n) + "!")
	fmt.Println(n, upper, len(n), n == "ada", n < upper)

	var total Count
	for i := 0; i < 4; i++ {
		total += Count(i)
	}
	total *= 2
	fmt.Println(total, int(total)+1, total%5)

	var on Flag = total > 10
	fmt.Println(on, !on)

	counts := map[Name]Count{n: total}
	counts[upper]++
	fmt.Println(counts[n], counts[upper], len(counts))
	list := []Celsius{c, warmer}
	fmt.Println(list, len(list))

	done := make(chan Count)
	go func() { done <- total + 1 }()
	fmt.Println(<-done)
}
