// A goroutine that chains pointer methods of a defined slice and a defined
// number that return their receivers: each call writes the same variable.
package main

import "fmt"

type Path []string

func (p *Path) Add(x string) *Path {
	*p = append(*p, x)
	return p
}

type Total float64

func (t *Total) Add(d float64) *Total {
	*t += Total(d)
	return t
}

func main() {
	done := make(chan string)
	go func() {
		var p Path
		p.Add("a").Add("b").Add("c")
		var t Total
		t.Add(1.5).Add(2)
		done <- fmt.Sprint(p, len(p), t)
	}()
	fmt.Println(<-done)
}
