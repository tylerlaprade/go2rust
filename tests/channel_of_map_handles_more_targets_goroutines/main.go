// More targets of a map received from a channel: an interface, an indexed
// target whose call runs before the receive, a defined map returned or
// sent, a parenthesized range variable, and a select case through a map
// pointer, which shares the received map.
package main

import "fmt"

type Counts map[string]int

func take(ch <-chan map[string]int) Counts { return <-ch }

func main() {
	ch := make(chan map[string]int, 4)

	// 1: a map received into an interface.
	sent := map[string]int{"a": 1}
	ch <- sent
	var dst any
	var ok bool
	dst, ok = <-ch
	got := dst.(map[string]int)
	got["b"] = 2
	fmt.Println(ok, len(sent))

	// 3: a defined map literal sent on a chan of maps.
	ch <- Counts{"x": 1}
	fmt.Println(<-ch)

	// 4: a received map returned as a defined map.
	ch <- map[string]int{"r": 3}
	c := take(ch)
	c["s"] = 4
	fmt.Println(len(c))

	// 5: the indexed target's call runs before the receive.
	maps := []map[string]int{nil, nil}
	index := func(ch chan map[string]int) int {
		ch <- map[string]int{"i": 5}
		return 1
	}
	maps[index(ch)], ok = <-ch
	fmt.Println(maps[1], ok)

	// 5b: f() and g() run in order, and the index reads k at the write,
	// after both: wide[11] gets the map.
	k := 0
	f := func() int { k = 1; return 1 }
	g := func() chan map[string]int {
		k = 10
		ready := make(chan map[string]int, 1)
		ready <- map[string]int{"k": 11}
		return ready
	}
	wide := make([]map[string]int, 12)
	wide[k+f()], ok = <-g()
	fmt.Println(wide[11], wide[2] == nil, ok)

	// 6: a parenthesized assignment to a range variable.
	ch <- map[string]int{"z": 6}
	close(ch)
	replacement := map[string]int{"y": 7}
	for m := range ch {
		(m) = replacement
		fmt.Println(m)
	}

	// 7: a select receive through a map pointer shares the map.
	ch2 := make(chan map[string]int, 1)
	shared := map[string]int{"s": 1}
	ch2 <- shared
	var target map[string]int
	p := &target
	select {
	case *p, ok = <-ch2:
		(*p)["t"] = 2
	}
	fmt.Println(ok, len(shared))

	done := make(chan bool)
	go func() {
		ch3 := make(chan map[string]int, 1)
		ch3 <- shared
		var into any
		into, ok = <-ch3
		into.(map[string]int)["u"] = 3
		done <- true
	}()
	<-done
	fmt.Println(len(shared))
}
