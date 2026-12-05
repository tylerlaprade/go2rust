package main

import (
	"fmt"
	"slices"
	"sort"
	"strconv"

	"example.com/genericcollections/coll"
)

type Temp float64

type Task struct {
	Name string
	Pri  int
}

func main() {
	nums := []int{4, 8, 15, 16, 23, 42}
	fmt.Println(coll.Sum(nums), coll.Mean(nums), coll.Sum([]Temp{20.5, 21}))
	strs := coll.Map(nums, strconv.Itoa)
	fmt.Println(strs, coll.Join(nums, func(n int) string { return fmt.Sprint(n * 2) }))
	evens := coll.Filter(nums, func(n int) bool { return n%2 == 0 })
	fmt.Println(evens, coll.ClampAll(nums, 5, 20))
	tasks := []Task{{"a", 2}, {"b", 1}, {"c", 2}}
	groups := coll.GroupBy(tasks, func(t Task) int { return t.Pri })
	keys := make([]int, 0, len(groups))
	for k := range groups {
		keys = append(keys, k)
	}
	sort.Ints(keys)
	for _, k := range keys {
		fmt.Print(k, groups[k], " ")
	}
	fmt.Println()
	pairs := coll.Zip([]string{"x", "y", "z"}, []float64{1.5, 2.5})
	fmt.Println(pairs, len(pairs), pairs[1].Key)
	fmt.Println(slices.Index(strs, "15"), coll.Counted("once"), coll.Calls())
}
