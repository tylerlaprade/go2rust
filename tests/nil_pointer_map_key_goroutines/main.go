// A nil pointer is one map key, however it is written: m[nil], a nil
// pointer variable, delete(m, nil) and m[nil]++ all reach it (#441).
package main

import "fmt"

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
	done := make(chan bool)
	go func() {
		m[nil] += 10
		done <- true
	}()
	<-done
	fmt.Println(m[p])
}
