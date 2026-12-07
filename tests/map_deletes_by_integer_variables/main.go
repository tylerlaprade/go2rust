// delete(m, k) with k an integer variable: a local, the variable a range
// assigns, a closure's capture and a field. Each deletes the entry of the
// key the variable holds.
package main

import "fmt"

type ID int

type Store struct {
	byID map[ID]string
	last ID
}

func (s *Store) Drop() { delete(s.byID, s.last) }

func keys(m map[int]int) []int {
	var ks []int
	for _, k := range []int{1, 7, 9, 42} {
		if _, ok := m[k]; ok {
			ks = append(ks, k)
		}
	}
	return ks
}

func main() {
	n := map[int]int{1: 1, 42: 2, 7: 3, 9: 4}
	x := 7
	delete(n, x)
	fmt.Println(keys(n))
	y := 9
	delete(n, y)
	y = 1
	delete(n, y)
	fmt.Println(keys(n))
	k := 0
	for k = range n {
		delete(n, k)
	}
	fmt.Println(len(n), k == 1 || k == 42)

	s := &Store{byID: map[ID]string{1: "a", 2: "b", 3: "c"}, last: 2}
	s.Drop()
	var id ID = 1
	drop := func() { delete(s.byID, id) }
	drop()
	fmt.Println(s.byID)

	counts := map[byte]int{'a': 1, 'b': 2, 'c': 3}
	var c byte = 'b'
	delete(counts, c)
	for c = 'a'; c <= 'c'; c++ {
		if counts[c] > 2 {
			delete(counts, c)
		}
	}
	fmt.Println(counts)
}
