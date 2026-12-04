package main

import (
	"fmt"
	"sort"
	"strings"
)

type Person struct {
	Name string
	Age  int
}

// People is the sort package's own example type.
type People []Person

func (p People) Len() int           { return len(p) }
func (p People) Less(i, j int) bool { return p[i].Age < p[j].Age }
func (p People) Swap(i, j int)      { p[i], p[j] = p[j], p[i] }

type Task struct{ ID int }

func (t *Task) String() string { return fmt.Sprintf("task#%d", t.ID) }

type Tasks []*Task

type Shape interface{ Area() int }

type Square struct{ Side int }

func (s Square) Area() int      { return s.Side * s.Side }
func (s Square) String() string { return fmt.Sprintf("square(%d)", s.Side) }

type Shapes []Shape

type Teams []People

type Team struct {
	Lead    string
	Members People
}

type List[T any] []T

func oldest(p People) People {
	out := append(People(nil), p...)
	sort.Slice(out, func(i, j int) bool { return out[i].Age > out[j].Age })
	return out[:1]
}

func main() {
	people := People{{"Ann", 30}, {"Bob", 25}, {"Cid", 41}}
	sort.Sort(people)
	fmt.Println(people)
	fmt.Printf("%v | %+v\n", people, people[:2])
	fmt.Println(oldest(people), people[0])

	sort.SliceStable(people, func(i, j int) bool { return people[i].Name > people[j].Name })
	fmt.Println(fmt.Sprint(people), len(people))

	fmt.Println(Tasks{{1}, {2}}, Shapes{Square{2}, Square{3}})

	team := Team{Lead: "Ann", Members: people[1:]}
	fmt.Println(team)
	fmt.Printf("%+v\n", team)

	teams := Teams{people[:1], People{{"Dee", 22}}, {{"Eve", 35}}, nil}
	fmt.Println(teams, len(teams[3]))
	teams[1][0].Age++
	fmt.Println(teams[1])

	byLead := map[string]People{"ann": team.Members}
	fmt.Println(byLead)
	fmt.Println(List[Person]{{"Fay", 50}}, List[string]{"x", "y"})

	var names []string
	for _, p := range people {
		names = append(names, strings.ToLower(p.Name))
	}
	fmt.Println(strings.Join(names, ","))
}
