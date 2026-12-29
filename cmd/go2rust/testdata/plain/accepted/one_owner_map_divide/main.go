package main

import "fmt"

type count int

func main() {
	m := map[int]int{1: 17, 2: 3}
	i := 1
	m[i] /= m[2]
	m[i] %= m[2]
	m[9] /= 2
	m[-1] %= 5
	fmt.Println(m[1], m[9], len(m))
	s := map[string]float64{"a": 9}
	k := "a"
	s[k] /= 4
	s["absent"] /= 2
	fmt.Println(k, s[k] == 2.25, s["absent"] == 0, len(s))
	c := map[string]count{}
	c[k] /= 3
	c[k+"b"] = 8
	c[k+"b"] %= 5
	fmt.Println(int(c["a"]), int(c["ab"]), k)
	z := 0
	m[i] /= z
}
