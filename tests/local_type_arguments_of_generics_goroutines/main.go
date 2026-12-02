package main

import (
	"cmp"
	"fmt"
	"slices"
	"strings"
	"sync"
)

// Every slices call below goes through the copies of the slices package.
// One function-local type argument used to stop all of them from being
// copied. Goroutines build the slice of local structs here.

func Map[T, U any](xs []T, f func(T) U) []U {
	out := make([]U, 0, len(xs))
	for _, x := range xs {
		out = append(out, f(x))
	}
	return out
}

type Box[T any] struct {
	Items []T
}

func (b *Box[T]) Add(x T) { b.Items = append(b.Items, x) }

func sortPeople() {
	type person struct {
		name string
		age  int
	}
	people := make([]person, 4)
	var wg sync.WaitGroup
	for i, p := range []person{{"Ana", 31}, {"Bo", 25}, {"Cy", 31}, {"Di", 19}} {
		wg.Add(1)
		go func(i int, p person) {
			defer wg.Done()
			people[i] = p
		}(i, p)
	}
	wg.Wait()
	slices.SortStableFunc(people, func(a, b person) int { return cmp.Compare(a.age, b.age) })
	fmt.Println(people)
	i := slices.IndexFunc(people, func(p person) bool { return p.name == "Cy" })
	fmt.Println("Cy at", i)
	names := Map(people, func(p person) string { return strings.ToUpper(p.name) })
	fmt.Println(names, slices.Index(names, "BO"), slices.Contains(names, "ZED"))
	fmt.Printf("%T %v\n", people[0], people[0])
}

func points() {
	// A second local type named like one in another function, and one
	// that refers to another local type.
	type person struct{ x, y int }
	type segment struct {
		from, to person
		label    string
	}
	segs := []segment{{person{3, 4}, person{0, 0}, "b"}, {person{1, 1}, person{2, 2}, "a"}}
	slices.SortFunc(segs, func(a, b segment) int { return strings.Compare(a.label, b.label) })
	fmt.Println(segs)
	idx, found := slices.BinarySearchFunc(segs, "b", func(s segment, l string) int { return strings.Compare(s.label, l) })
	fmt.Println(idx, found)
	var box Box[person]
	box.Add(person{5, 6})
	box.Add(segs[0].to)
	fmt.Printf("%T %v %d\n", box.Items[0], box.Items, len(box.Items))
	maxSeg := slices.MaxFunc(segs, func(a, b segment) int { return cmp.Compare(a.from.x, b.from.x) })
	fmt.Println(maxSeg.label)
}

func main() {
	sortPeople()
	points()
	words := []string{"pear", "fig", "kiwi"}
	slices.Sort(words)
	fmt.Println(words, slices.Index(words, "kiwi"))
}
