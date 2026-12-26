package main

import (
	"fmt"
	"math/rand"
	"os"
)

type tree struct {
	left, right *tree
	n           int
}

func grow(depth int) *tree {
	if depth == 0 {
		return nil
	}
	return &tree{grow(depth - 1), grow(depth - 1), depth}
}

func (t *tree) sum() int {
	if t == nil {
		return 0
	}
	return t.n + t.left.sum() + t.right.sum()
}

func (t *tree) insert(n int) *tree {
	if t == nil {
		return &tree{n: n}
	}
	if n < t.n {
		t.left = t.left.insert(n)
	} else {
		t.right = t.right.insert(n)
	}
	return t
}

func some(percent int) []*tree {
	r := rand.New(rand.NewSource(1))
	all := make([]*tree, 1<<14)
	for i := range all {
		if r.Intn(100) >= percent {
			all[i] = &tree{n: i}
		}
	}
	return all
}

func total(all []*tree) int {
	s := 0
	for range 2000 {
		for _, t := range all {
			if t != nil {
				s += t.n
			}
		}
	}
	return s
}

func count(all []*tree) int {
	s := 0
	for range 2000 {
		for _, t := range all {
			if t == nil {
				s++
			}
		}
	}
	return s
}

type list struct {
	next *list
	n    int
}

var cases = []struct {
	name string
	run  func() int
}{
	{"tree sum", func() int {
		t, s := grow(12), 0
		for range 3000 {
			s += t.sum()
		}
		return s
	}},
	{"tree insert", func() int {
		r, s := rand.New(rand.NewSource(2)), 0
		for range 2000 {
			var t *tree
			for range 500 {
				t = t.insert(r.Intn(1 << 20))
			}
			s += t.sum()
		}
		return s
	}},
	{"short lists", func() int {
		heads, s := make([]*list, 4096), 0
		for i := range heads {
			for n := range i % 4 {
				heads[i] = &list{heads[i], n}
			}
		}
		for range 8000 {
			for _, l := range heads {
				for ; l != nil; l = l.next {
					s += l.n
				}
			}
		}
		return s
	}},
	{"half nil", func() int { return total(some(50)) }},
	{"mostly nil", func() int { return total(some(90)) }},
	{"all nil", func() int { return total(some(100)) }},
	{"count half nil", func() int { return count(some(50)) }},
	{"count mostly nil", func() int { return count(some(90)) }},
}

func main() {
	for _, c := range cases {
		if len(os.Args) < 2 || os.Args[1] == c.name {
			fmt.Println(c.name, c.run())
		}
	}
}
