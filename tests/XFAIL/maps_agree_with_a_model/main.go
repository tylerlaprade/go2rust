package main

import "fmt"

type entry struct{ k, v int }

// A map agrees with a model of it kept in a slice through twenty
// thousand random assignments and deletions, as its size passes eight
// entries both ways and it empties again: in its length, in every
// lookup, and in what a range over it produces.
func main() {
	m := map[int]int{}
	var model []entry
	find := func(k int) int {
		for i, e := range model {
			if e.k == k {
				return i
			}
		}
		return -1
	}
	seed := uint64(1)
	ok := true
	for step := 0; step < 20000; step++ {
		seed = seed*6364136223846793005 + 1442695040888963407
		span := []int{4, 12, 40, 6, 200, 3}[step/3400]
		k := int((seed >> 33) % uint64(span))
		if (seed>>20)%3 == 0 {
			delete(m, k)
			if i := find(k); i >= 0 {
				model = append(model[:i], model[i+1:]...)
			}
		} else {
			m[k] = step
			if i := find(k); i >= 0 {
				model[i].v = step
			} else {
				model = append(model, entry{k, step})
			}
		}
		ok = ok && len(m) == len(model)
		for probe := 0; probe < span; probe++ {
			v, found := m[probe]
			i := find(probe)
			ok = ok && found == (i >= 0) && (i < 0 || model[i].v == v)
		}
		seen := 0
		for k, v := range m {
			i := find(k)
			ok = ok && i >= 0 && model[i].v == v
			seen++
		}
		ok = ok && seen == len(model)
	}
	fmt.Println(len(m), ok)
}
