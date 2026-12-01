package dep

import "fmt"

type Names []string

type Grid [2][2]int

type Scores map[string]int

type Item struct{ N int }

type Items []Item

type Ptrs []*Item

type Tagged []int

func (t Tagged) String() string { return fmt.Sprint("tagged", len(t)) }

type names []string

func Hidden() any { return names{"x", "y"} }

type ByName map[string]Item
