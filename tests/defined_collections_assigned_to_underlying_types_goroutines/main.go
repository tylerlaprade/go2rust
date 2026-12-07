package main

import (
	"fmt"
	"sync"
)

type IDs []int

type Counter map[string]int

type box struct {
	raw []int
	ids IDs
	m   map[string]int
	ctr Counter
}

func (s IDs) Sum() int {
	t := 0
	for _, v := range s {
		t += v
	}
	return t
}

func (c Counter) Inc(k string) { c[k]++ }

func toRaw(s IDs) []int                  { return s }
func toIDs(s []int) IDs                  { return s }
func toMap(c Counter) map[string]int     { return c }
func toCounter(m map[string]int) Counter { return m }

func pair() ([]int, Counter) {
	ids := IDs{7}
	m := map[string]int{"k": 1}
	return ids, m
}

func takeRaw(s []int) int {
	s = append(s, 99)
	return len(s)
}

func takeIDs(s IDs) int { return s.Sum() }

func takeMap(m map[string]int) int {
	m["seen"] = 1
	return len(m)
}

func takeCounter(c Counter) int { return len(c) }

func all(lists ...IDs) int {
	n := 0
	for _, l := range lists {
		n += l.Sum()
	}
	return n
}

func main() {
	ids := IDs{1, 2}
	raw := []int{3, 4, 5}
	ctr := Counter{"a": 1}
	m := map[string]int{"b": 2, "c": 3}

	var r1 []int = ids
	var i1 IDs = raw
	var m1 map[string]int = ctr
	var c1 Counter = m
	fmt.Println(r1, i1, m1, c1, i1.Sum())

	r1 = i1
	i1 = []int{9}
	m1 = c1
	c1 = map[string]int{"z": 0}
	c1.Inc("z")
	fmt.Println(r1, i1, m1, c1, ids, raw)

	fmt.Println(toRaw(ids), toIDs(raw).Sum(), toMap(ctr), toCounter(m))
	fmt.Println(takeRaw(ids), takeIDs(raw), takeMap(ctr), takeCounter(m), ids, ctr)
	a, b := pair()
	fmt.Println(a, b, all(raw, ids, []int{10}))

	bx := box{raw: ids, ids: raw, m: ctr, ctr: m}
	bx.ids = append(bx.ids, 6)
	fmt.Println(bx.raw, bx.ids, bx.m, bx.ctr, raw)
	lists := [][]int{ids, raw}
	named := []IDs{raw, ids}
	named = append(named, []int{8})
	byName := map[string]Counter{"x": m}
	fmt.Println(lists, named, byName, named[2].Sum())

	shared := []int(nil)
	shared = ids
	shared[0] = 100
	var alias Counter = m
	var wg sync.WaitGroup
	var mu sync.Mutex
	for _, k := range []string{"new", "new"} {
		wg.Add(1)
		go func() {
			defer wg.Done()
			mu.Lock()
			defer mu.Unlock()
			alias[k] = 1
		}()
	}
	wg.Wait()
	fmt.Println(ids, len(m), m["new"])

	ch := make(chan []int, 1)
	go func() { ch <- ids }()
	got := <-ch
	got[1] = 200
	fmt.Println(got, ids)
}
