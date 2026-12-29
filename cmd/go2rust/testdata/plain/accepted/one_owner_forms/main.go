package main

import "fmt"

type point struct {
	X    int
	Name string
}

type price int

func give() int { return 3 }

func main() {
	var s []int
	t := make([]string, 2)
	u := make([]int, 0, 4)
	n := 3
	w := make([]price, n)
	ps := []point{{1, "a"}}
	s = append(s, 1)
	s = append(s, 2, s[0])
	s[0] = 5
	s[n-2] += 7
	s[1]++
	s[1] /= 2
	t[0] = "x"
	t[1] += t[0]
	t = append(t, t[0])
	u = append(u, give())
	u[0] = give()
	w[1] += 2
	w[2] = price(4)
	ps[0].X = 4
	ps[0].Name += "b"
	ps = append(ps, point{2, "c"}, ps[0])
	p := ps[1]
	m := map[string]int{}
	k := "k"
	m[k] = 1
	m[k] += 2
	m["z"]++
	delete(m, k)
	m[k] = len(m)
	q := make(map[int]string)
	q[1] = "one"
	q[1] += "s"
	delete(q, 2)
	for i, x := range s {
		fmt.Println(i, x)
	}
	var grid [2][3]int
	grid[1][2] = 4
	x, ok := m["z"]
	fmt.Println(len(s), t[1], len(u), int(w[1]), p.X, p.Name, m[k], q[1], x, ok, grid[1][2])
}
