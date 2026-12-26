package main

import (
	"errors"
	"fmt"
	"slices"
	"strconv"
	"time"

	"github.com/samber/lo"
	lop "github.com/samber/lo/parallel"
)

type person struct {
	Name string
	Age  int
}

func main() {
	n := []int{3, 1, 4, 1, 5, 9, 2, 6}
	people := []person{{"ann", 30}, {"bob", 20}, {"cy", 30}}
	fmt.Println(lo.Map(n, func(x, i int) string { return strconv.Itoa(x * i) }), lo.Filter(n, func(x, _ int) bool { return x > 2 }), lo.Reduce(n, func(a, x, _ int) int { return a + x }, 0))
	fmt.Println(lo.Uniq(n), lo.Chunk(n, 3), lo.Reverse(slices.Clone(n)), lo.Flatten([][]int{{1}, {2, 3}}), lo.Compact([]string{"", "a", ""}))
	fmt.Println(lo.GroupBy(people, func(p person) int { return p.Age }), lo.KeyBy(people, func(p person) string { return p.Name }), lo.CountValues(n))
	p, ok := lo.Find(people, func(p person) bool { return p.Age < 25 })
	fmt.Println(p, ok, lo.MaxBy(people, func(a, b person) bool { return a.Age > b.Age }), lo.SumBy(people, func(p person) int { return p.Age }))
	keys := lo.Keys(map[string]int{"b": 1, "a": 2})
	slices.Sort(keys)
	fmt.Println(keys, lo.Invert(map[string]int{"b": 1, "a": 2}), lo.PickByKeys(map[string]int{"b": 1, "a": 2}, []string{"a"}), lo.MapValues(map[string]int{"b": 1}, func(v int, k string) string { return k + fmt.Sprint(v) }))
	l, r := lo.Difference(n, []int{1, 2, 7})
	fmt.Println(l, r, lo.Intersect(n, []int{1, 2, 7}), lo.Union(n, []int{7}), lo.Zip2([]int{1, 2}, []string{"a"}), lo.PartitionBy(n, func(x int) bool { return x%2 == 0 }))
	fmt.Println(lo.Ternary(ok, "yes", "no"), lo.If(false, 1).ElseIf(true, 2).Else(3), lo.Switch[int, string](2).Case(1, "one").Default("many"), lo.CoalesceOrEmpty("", "x"))
	fmt.Println(*lo.ToPtr(3), lo.FromPtrOr(nil, 4), lo.Must(strconv.Atoi("12")), lo.RangeWithSteps(0, 10, 3), lo.Clamp(20, 0, 10), lo.Substring("hello", -3, 2), lo.PascalCase("some_words here"), lo.Words("helloWorld2Go"))
	fmt.Println(lop.Map(n, func(x, _ int) int { return x * x }))
	tries, err := lo.Attempt(5, func(i int) error {
		if i < 3 {
			return errors.New("not yet")
		}
		return nil
	})
	fmt.Println(tries, err, lo.Try(func() error { panic("x") }))
	fmt.Println(lo.TryWithErrorValue(func() error { panic("y") }))
	calls := 0
	d, cancel := lo.NewDebounce(20*time.Millisecond, func() { calls++ })
	for range 5 {
		d()
	}
	time.Sleep(200 * time.Millisecond)
	cancel()
	fmt.Println(calls)
	ch := lo.SliceToChannel(2, n)
	items, size, _, open := lo.Buffer(ch, 5)
	fmt.Println(items, size, open)
	func() {
		defer func() { fmt.Println("recovered", recover()) }()
		lo.Must0(errors.New("bad"), "while %s", "testing")
	}()
}
