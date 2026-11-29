// A nil pointer is one map key, however it is written: m[nil], a nil
// pointer variable, delete(m, nil) and m[nil]++ all reach it (#441).
// A pointer to a variable that holds a nil value is a key of its own,
// not the nil key (#446).
package main

import "fmt"

type node struct {
	next *node
	v    int
}

func main() {
	m := map[*int]int{}
	m[nil] = 3
	x := 1
	m[&x] = 4
	fmt.Println(m[nil], len(m))
	v, ok := m[nil]
	fmt.Println(v, ok)
	m[nil]++
	delete(m, nil)
	_, ok = m[nil]
	fmt.Println(ok, len(m))
	var p *int
	m[p] = 5
	fmt.Println(m[nil])

	// A pointer to a nil slice or interface variable isn't a nil pointer:
	// each is a key of its own, and stays it when the variable is set.
	var a, b []int
	sk := map[*[]int]int{}
	sk[&a] = 1
	sk[&b] = 2
	a = []int{1}
	fmt.Println(sk[&a], sk[&b], len(sk))
	for _, ap := range []*[]int{&a, &b} {
		delete(sk, ap)
	}
	fmt.Println(len(sk))
	var ia, ib any
	ik := map[*any]int{}
	ik[&ia] = 1
	ik[&ib] = 2
	ia = 3
	fmt.Println(ik[&ia], len(ik))
	// A pointer field that points at its own struct is a key too.
	n := &node{v: 7}
	n.next = n
	nk := map[*node]int{}
	nk[n.next] = n.v
	fmt.Println(nk[n], len(nk))
	done := make(chan bool)
	go func() {
		m[nil] += 10
		done <- true
	}()
	<-done
	fmt.Println(m[p])
}
