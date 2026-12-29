package main

import (
	"fmt"
	"math"
	"strings"
)

type color string
type meters float64
type grid [3][4]int
type point struct{ x, y int }
type line struct {
	point
	to   point
	name string
}

const limit = 10
const ratio float64 = 0.5

const (
	zero = iota
	a
	b
)

func f(n int) (string, bool) { return strings.TrimSpace(" q "), n > 1 }

func (l line) length() int { return l.to.x - l.x }

func main() {
	const local = "loc"
	fmt.Println()
	fmt.Println(local, limit, ratio, b, 2.5, -7, math.MaxInt8, 'x')
	var c color = "blue"
	c += "ish"
	fmt.Println(string(c), c == "red", c < "red", len(c))
	m := meters(2)
	m = m / 3
	fmt.Println(m > 0.5, zero, int64(limit), uint8(3)/2)
	var g grid
	g[1][2]++
	g[1][2] += 4
	for i, row := range g {
		for j := range row {
			if row[j] == 0 {
				continue
			}
			fmt.Println(i, j, row[j], g[i][j])
		}
	}
	l := line{point{1, 2}, point{y: 3}, "n"}
	fmt.Println(l.length(), l.x, l.point == l.to)
	words := []string{"a", "b"}
	for _, w := range words {
		w += "!"
		fmt.Println(w, words[0], len(words))
	}
	for i := range words {
		fmt.Println(i)
	}
	for range 3 {
	}
	for i := range 3 {
		fmt.Println(i)
	}
	kvs := map[string]string{"a": "apple"}
	for k, v := range kvs {
		fmt.Println(k, v, kvs[k], len(kvs))
	}
	for k := range kvs {
		fmt.Println(k)
	}
	if v, ok := kvs["q"]; !ok {
		fmt.Println(v)
	}
	s, ok := f(3)
	x := 5
	x /= 2
	x <<= 1
	x &^= 4
	var small int8 = int8(x)
	var u uint = uint(x)
	u /= 3
	fmt.Println(s, ok, small, u, float64(x)*1.5 > 2, -x, ^x)
	names := [2]string{"p", "q"}
	for _, n := range names {
		fmt.Println(n + local)
	}
	var big [100]bool
	big[7] = true
	switch {
	case x > 3 && big[7]:
		fmt.Println("yes")
		fallthrough
	case x < 0:
		fmt.Println("fell")
	default:
	}
outer:
	for i := 0; i < 3; i++ {
		for {
			if i == 1 {
				continue outer
			}
			break
		}
		fmt.Printf("%d\n", i)
	}
}
