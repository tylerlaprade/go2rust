package main

import "fmt"

type Level int

type Name string

func main() {
	levels := []Level{2, 0, 1}
	p := &levels[0]
	*p += 5
	*p *= 2
	ints := []int{2, 0}
	q := &ints[1]
	*q += 5
	*q++
	*q--
	*q <<= 2
	names := []string{"a", "b"}
	n := &names[1]
	*n += "c"
	typed := []Name{"x"}
	t := &typed[0]
	*t += "y"
	arr := [3]float64{1.5, 2, 3}
	f := &arr[2]
	*f /= 2
	*f++
	fmt.Println(levels, *p, ints, *q, names, *n, typed, arr, *f)
	add := func(d int) { *q += d }
	add(3)
	// The closure wrote through its own copy of q, which is still here.
	fmt.Println(ints, *q)
	scale := func(by float64) { *f *= by }
	scale(4)
	fmt.Println(arr, *f)

	// The right-hand side runs before the element is read: a change it
	// makes to the element is the one updated.
	words := []string{"a"}
	w := &words[0]
	suffix := func() string { words[0] = "b"; return "c" }
	*w += suffix()
	nums := []int{1}
	m := &nums[0]
	bump := func() int { nums[0] = 10; return 5 }
	*m += bump()
	fmt.Println(words, nums)

	// A parenthesized target, and a string variable appended, which keeps
	// its value.
	s := []int{1, 2}
	sp := &s[0]
	*(sp) += 3
	(*sp)++
	arr2 := [2]int{5, 6}
	ap := &arr2[1]
	*(ap)--
	tail := "x"
	*w += tail
	*(w) += tail
	fmt.Println(s, arr2, words, tail)
}
