package main

import "fmt"

type price int
type word string
type box struct{ V [2]int }

func give() int { return 1 }

func main() {
	s := []int{3, 1, 2}
	for i := range s {
		for j := i + 1; j < len(s); j++ {
			if s[j] < s[i] {
				s[i], s[j] = s[j], s[i]
			}
		}
	}
	s[give()] += give()
	s[1] -= s[0]
	s[1] <<= 2
	s[1] %= 3
	m := map[string]price{}
	m["a"] += 3
	m["a"] /= 2
	m["a"]--
	c := map[string]word{}
	c["a"] += "b"
	c["a"] += c["a"]
	f := map[string]float64{}
	f["x"] += 1.5
	f["x"] *= f["x"]
	bs := make([]box, 2)
	bs[1].V[0] = 4
	bs[1].V[give()]++
	ws := make([]word, 1)
	ws[0] += "q"
	ws = append(ws, "z", ws[0])
	k := 2
	k, s[0] = 1, k
	b := map[bool]int{}
	b[s[0] == 2]++
	b[true], k = 5, 6
	i, j := 0, 1
	s[i], b[false] = 4, j
	switch {
	case len(s) > 2:
		b[true]++
	}
	fmt.Println(s[0], s[1], int(m["a"]), string(c["a"]), f["x"] == 2.25, bs[1].V[0], bs[1].V[1], string(ws[2]), k, b[true], b[false], i)
}
