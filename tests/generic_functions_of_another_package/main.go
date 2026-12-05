package main

import (
	"fmt"
	"slices"

	"example.com/genericfuncspkg/util"
)

type Task struct {
	Name string
	Done bool
}

func main() {
	names := []string{"ann", "bob", "cy"}
	fmt.Println(util.Index(names, "bob"), util.Index(names, "zed"), util.Index([]int{3, 1, 4}, 4))
	last, ok := util.Last(names)
	_, okEmpty := util.Last([]float64{})
	fmt.Println(last, ok, okEmpty)
	tasks := []*Task{{"a", true}, {"b", false}, {"c", true}}
	fmt.Println(util.Count(tasks, func(t *Task) bool { return t.Done }))
	util.Reverse(tasks)
	util.Reverse(names)
	fmt.Println(tasks[0].Name, names)
	fmt.Println(util.Seen("x"), util.Seen(2), util.SeenCount())
	fmt.Println(slices.Contains(names, "cy"))
}
