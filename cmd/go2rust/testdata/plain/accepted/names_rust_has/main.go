package main

import (
	"errors"
	"fmt"
	"os"
)

type Option struct{ Name string }

type Result struct {
	First, Last Option
	Count       int
}

type Vec struct{ X, Y int }

type String struct{ Text string }

type HashMap struct{ Size int }

type HashSet struct{ Size int }

type Default struct{ On bool }

type Clone struct{ Of string }

type Copy struct{ N int }

type Write struct{ To string }

type Rc struct{ N int }

type Cell struct{ N int }

type IntSlice struct{ N int }

type Element struct{ N int }

func options(names []string) Result {
	counts := map[string]int{}
	seen := []string{}
	for _, name := range names {
		counts[name]++
		seen = append(seen, name)
	}
	return Result{Option{seen[0]}, Option{seen[1]}, counts["a"]}
}

func check(n int) error {
	if n > 2 {
		return errors.New("too big")
	}
	return nil
}

func main() {
	r := options([]string{"a", "b", "a"})
	fmt.Println(r.First.Name, r.Last.Name, r.Count)
	v, s, h, d := Vec{1, 2}, String{"text"}, HashMap{3}, Default{}
	fmt.Println(v.X+v.Y, s.Text, h.Size, d.On, HashSet{4}.Size)
	c := Clone{"x"}
	t := c
	fmt.Println(t.Of, c.Of, Copy{5}.N, Write{"out"}.To, Rc{6}.N, Cell{7}.N)
	list := []int{1, 2, 3}
	p := &list[1]
	*p += 5
	fmt.Println(list[1], IntSlice{8}.N, Element{9}.N)
	if err := check(3); err != nil {
		fmt.Println(err)
		os.Exit(3)
	}
}
