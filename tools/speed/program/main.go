package main

import (
	"fmt"
	"os"
	"strings"

	"speed/shape"
)

const operations = 200_000_000

type table [64]int

type point struct{ x, y, z int }

type area interface{ area() int }

func (p point) area() int { return p.x*p.y + p.z }

func arrayBehindPointer(n int, a *table) int {
	total := 0
	for i := 0; i < n; i++ {
		total += a[i&63]
	}
	return total
}

func localArray(n int) int {
	var a [64]int
	for i := range a {
		a[i] = i
	}
	total := 0
	for i := 0; i < n; i++ {
		total += a[i&63]
	}
	return total
}

func signedShift(n, by int) int {
	total := 0
	for i := 0; i < n; i++ {
		total += i >> by
	}
	return total
}

func unsignedShift(n int, by uint) int {
	total := 0
	for i := 0; i < n; i++ {
		total += i >> by
	}
	return total
}

func divisionByConstant(n int) int {
	total := 0
	for i := 0; i < n; i++ {
		total += i / 7
	}
	return total
}

func remainderByConstant(n int) int {
	total := 0
	for i := 0; i < n; i++ {
		total += i % 26
	}
	return total
}

func remainderByVariable(n, by int) int {
	total := 0
	for i := 0; i < n; i++ {
		total += i % by
	}
	return total
}

func stringBuilder(rounds, length int) int {
	total := 0
	for i := 0; i < rounds; i++ {
		var b strings.Builder
		for j := 0; j < length; j++ {
			b.WriteByte(byte(j))
		}
		total += b.Len()
	}
	return total
}

func boxing(rounds, n int) int {
	total := 0
	for i := 0; i < rounds; i++ {
		areas := make([]area, 0, n)
		for j := 0; j < n; j++ {
			areas = append(areas, point{j, 2, 3})
		}
		for _, a := range areas {
			total += a.area()
		}
	}
	return total
}

func packageMethod(n int) int {
	c := &shape.Counter{}
	for i := 0; i < n; i++ {
		c.Add(i & 3)
	}
	return c.Total()
}

func packageGrid(n int) int {
	g := shape.NewGrid(64, 64)
	for i := 0; i < n; i++ {
		x, y := i&63, (i>>6)&63
		g.Set(x, y, g.At(x, y)+i&15)
	}
	return g.At(5, 5)
}

func packageNestedCalls(n int) int {
	g := shape.NewGrid(64, 64)
	g.Set(3, 3, 7)
	total := 0
	for i := 0; i < n; i++ {
		total += g.Near(i&63, (i>>6)&63)
	}
	return total
}

func plainDefers(n int) int {
	total := 0
	for i := 0; i < n; i++ {
		addLater(&total, i&3)
	}
	return total
}

//go:noinline
func addLater(total *int, i int) {
	defer func() { *total += i }()
	*total++
}

func recoveredPanics(rounds, depth int) int {
	total := 0
	for i := 0; i < rounds; i++ {
		total += recovered(depth, i&3)
	}
	return total
}

//go:noinline
func recovered(depth, value int) (n int) {
	defer func() { n = recover().(int) }()
	return panicBelow(depth, value)
}

//go:noinline
func panicBelow(depth, value int) int {
	if depth == 0 {
		panic(value)
	}
	return panicBelow(depth-1, value) + 1
}

func main() {
	given := len(os.Args)
	cases := []struct {
		name string
		run  func() int
	}{
		{"array behind a pointer", func() int { return arrayBehindPointer(operations, &table{1, 2, 3}) }},
		{"local array", func() int { return localArray(operations) }},
		{"shift by a signed count", func() int { return signedShift(operations, given) }},
		{"shift by an unsigned count", func() int { return unsignedShift(operations, uint(given)) }},
		{"division by a constant", func() int { return divisionByConstant(operations) }},
		{"remainder by a constant", func() int { return remainderByConstant(operations) }},
		{"remainder by a variable", func() int { return remainderByVariable(operations, given+24) }},
		{"strings.Builder", func() int { return stringBuilder(5000, 10_000) }},
		{"values in an interface", func() int { return boxing(10, 1_000_000) }},
		{"method in another package", func() int { return packageMethod(operations) }},
		{"grid in another package", func() int { return packageGrid(operations) }},
		{"nested calls in another package", func() int { return packageNestedCalls(operations) }},
		{"deferred call", func() int { return plainDefers(20_000_000) }},
		{"recovered panic", func() int { return recoveredPanics(100_000, 1) }},
		{"recovered panic beneath many calls", func() int { return recoveredPanics(5_000, 1000) }},
	}
	for _, c := range cases {
		if given == 1 {
			fmt.Println(c.name)
		} else if os.Args[1] == c.name {
			fmt.Println(c.run())
		}
	}
}
