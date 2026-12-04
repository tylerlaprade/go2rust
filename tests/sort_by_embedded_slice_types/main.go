package main

import (
	"fmt"
	"sort"
)

type Person struct {
	Name string
	Age  int
}

type People []Person

func (p People) Len() int      { return len(p) }
func (p People) Swap(i, j int) { p[i], p[j] = p[j], p[i] }

type ByName struct{ People }

func (b ByName) Less(i, j int) bool { return b.People[i].Name < b.People[j].Name }

type ByAge struct{ People }

func (b ByAge) Less(i, j int) bool { return b.People[i].Age < b.People[j].Age }

type Named interface {
	sort.Interface
	NameAt(i int) string
}

type Roster interface {
	Named
	Title() string
}

type team struct{ ByName }

func (t team) NameAt(i int) string { return t.People[i].Name }
func (t team) Title() string       { return "team" }

func main() {
	var r Roster = team{ByName{People{{"zed", 1}, {"amy", 2}}}}
	sort.Sort(r)
	fmt.Println(r.Title(), r.Len(), r.NameAt(0))
	ps := People{{"cy", 30}, {"al", 25}, {"bo", 35}}
	sort.Sort(ByName{ps})
	for _, p := range ps {
		fmt.Print(p.Name, " ")
	}
	fmt.Println()
	sort.Sort(ByAge{ps})
	for _, p := range ps {
		fmt.Print(p.Name, " ")
	}
	fmt.Println()
	sort.Sort(sort.Reverse(ByAge{ps}))
	fmt.Println(ps[0].Name)
}
