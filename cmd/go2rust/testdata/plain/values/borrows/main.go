package main

import "fmt"

func head(a []int) int  { return a[0] }
func first(a []int) int { return head(a) }
func show(a []string) {
	for _, s := range a {
		s += "?"
		fmt.Println(s)
	}
}

func main() {
	x := []int{2}
	y := []int{3}
	p := &y[0]
	*p = 4
	fmt.Println(first(x), first(y))
	a := []string{"a", "b"}
	show(a)
	fmt.Println(a[0])
}
