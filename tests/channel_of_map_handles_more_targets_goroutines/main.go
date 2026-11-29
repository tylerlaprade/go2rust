// More targets of a map received from a channel: an interface, an indexed
// target whose call runs before the receive, a defined map returned or
// sent, a parenthesized range variable, and a select case through a map
// pointer, which shares the received map.
package main

import "fmt"

type Counts map[string]int

type Ready bool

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
	k = 0
	wide[int(k+f())], ok = <-g()
	fmt.Println(len(wide[11]), wide[2] == nil)
	// s[:] is made before g2() rebinds s: the map goes into a's element.
	a := []map[string]int{nil}
	s := a
	g2 := func() chan map[string]int {
		s = []map[string]int{nil}
		c := make(chan map[string]int, 1)
		c <- map[string]int{"s": 1}
		return c
	}
	at := func() int { return 0 }
	s[:][at()], ok = <-g2()
	fmt.Println(a[0], s[0] == nil)
	// The map literal is made before g2() rebinds s, around a's slice.
	a = []map[string]int{nil}
	s = a
	map[int][]map[string]int{0: s}[0][at()], ok = <-g2()
	fmt.Println(a[0], s[0] == nil)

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

	// 8: every target's operands are read before either is written:
	// maps2[0]["ok"] is set in the map maps2[0] held before the receive,
	// and flags[mi["i"]+zero()] reads the map mi held before.
	old := map[string]bool{}
	maps2 := []map[string]bool{old}
	first := func() int { return 0 }
	bch := make(chan map[string]bool, 1)
	bch <- map[string]bool{"new": true}
	maps2[first()], maps2[0]["ok"] = <-bch
	fmt.Println(old, maps2[0])
	mi := map[string]int{"i": 0}
	flags := []bool{false, false}
	zero := func() int { return 0 }
	ich := make(chan map[string]int, 1)
	ich <- map[string]int{"i": 1}
	mi, flags[mi["i"]+zero()] = <-ich
	fmt.Println(mi, flags)

	// 9: an && in a target runs before the receive's call.
	flag, enabled := true, true
	byOK := map[bool]map[string]int{}
	ready := func() chan map[string]int {
		flag = false
		c := make(chan map[string]int, 1)
		c <- map[string]int{"r": 1}
		return c
	}
	byOK[flag && enabled], ok = <-ready()
	fmt.Println(byOK[true], byOK[false] == nil, ok)

	// 10: v, ok := <-ch with v already a Counts assigns it.
	var counts Counts
	cch := make(chan map[string]int, 1)
	cch <- map[string]int{"z": 1}
	counts, okd := <-cch
	counts["x"] = 1
	fmt.Println(len(counts), okd)

	// 11: m, n := <-ch, 0 takes the received map.
	nch := make(chan map[string]int, 1)
	shared2 := map[string]int{"q": 1}
	nch <- shared2
	mm, n := <-nch, 0
	mm["r"] = 2
	fmt.Println(len(shared2), n)

	// 12: a select receive into a slot with a defined bool ok.
	var into map[string]int
	pi := &into
	sch := make(chan map[string]int, 1)
	sch <- map[string]int{"a": 1}
	var got2 Ready
	select {
	case *pi, got2 = <-sch:
	}
	fmt.Println(len(into), got2)
}
