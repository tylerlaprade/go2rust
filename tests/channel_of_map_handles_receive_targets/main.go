package main

// A map received from a channel of maps goes into a field, a map, an
// array, an interface, a defined map type, a package-level variable or a
// var declaration as the sent map (#346).

import "fmt"

type Counts map[string]int

type holder struct {
	m map[string]int
}

var global map[string]int

// fill receives into the map p points to.
func fill(p *map[string]int, ch chan map[string]int) bool {
	var ok bool
	*p, ok = <-ch
	return ok
}

// size takes a defined map type, as a method's parameter.
func (h holder) size(c Counts) int {
	return len(c) + len(h.m)
}

type countsBox struct {
	c Counts
}

func total(c Counts) int {
	n := 0
	for _, v := range c {
		n += v
	}
	return n
}

func main() {
	ch := make(chan map[string]int, 2)
	m := map[string]int{"a": 1, "b": 2}

	ch <- m
	fmt.Println(total(<-ch))

	ch <- m
	fmt.Println(holder{}.size(<-ch))
	ch <- m
	boxed := countsBox{c: <-ch}
	fmt.Println(len(boxed.c))

	ch <- m
	h := holder{m: <-ch}
	h.m["c"] = 3
	fmt.Println(len(m))

	ch <- m
	mm := map[string]map[string]int{}
	mm["k"] = <-ch
	mm["k"]["d"] = 4
	fmt.Println(len(m))

	ch <- m
	var x any = <-ch
	fmt.Println(len(x.(map[string]int)))

	ch <- m
	fmt.Printf("%v %d\n", <-ch, len(m))

	ch <- nil
	if got := <-ch; got == nil {
		fmt.Println("nil map")
	}

	ch <- m
	arr := [2]map[string]int{<-ch, nil}
	arr[0]["e"] = 5
	fmt.Println(len(m), arr[1] == nil)

	done := make(chan bool)
	go func() {
		got := <-ch
		got["f"] = 6
		done <- true
	}()
	ch <- m
	<-done
	fmt.Println(len(m))

	ch <- m
	ch <- m
	var typed map[string]int = <-ch
	typed["g"] = 7
	var inferred = <-ch
	inferred["h"] = 8
	ch <- nil
	var none map[string]int = <-ch
	fmt.Println(len(m), none == nil)

	ch <- m
	var counts Counts = <-ch
	counts["i"] = 9
	ch <- m
	var pair, y = <-ch, 1
	pair["j"] = 10
	fmt.Println(len(m), y)

	var ok, okGlobal, okInto bool
	ch <- m
	global, okGlobal = <-ch
	global["k"] = 11
	var into Counts
	ch <- m
	into, okInto = <-ch
	into["l"] = 12
	var h2 holder
	ch <- m
	h2.m, ok = <-ch
	h2.m["n"] = 13
	fmt.Println(len(m), okGlobal, okInto, ok)
	close(ch)
	global, ok = <-ch
	into, _ = <-ch
	h2.m, _ = <-ch
	fmt.Println(global == nil, into == nil, h2.m == nil, ok)

	viaPtr := make(chan map[string]int, 2)
	var pointed map[string]int
	ptr := &pointed
	viaPtr <- m
	*ptr, ok = <-viaPtr
	var filled map[string]int
	viaPtr <- m
	fmt.Println(fill(&filled, viaPtr), len(filled), len(pointed), ok)
	close(viaPtr)
	*ptr, ok = <-viaPtr
	fmt.Println(pointed == nil, ok, fill(&filled, viaPtr), filled == nil)

	slots := make(chan map[string]int, 4)
	src := map[string]int{"a": 1}
	maps := []map[string]int{nil, nil}
	fixed := [2]map[string]int{}
	nested := map[string]map[string]int{}
	slots <- src
	maps[0], ok = <-slots
	maps[0]["b"] = 2
	slots <- src
	fixed[1], ok = <-slots
	fixed[1]["c"] = 3
	slots <- src
	nested["k"], ok = <-slots
	nested["k"]["d"] = 4
	fmt.Println(len(src), ok)
	close(slots)
	maps[0], ok = <-slots
	fixed[1], _ = <-slots
	nested["k"], _ = <-slots
	fmt.Println(maps[0] == nil, fixed[1] == nil, nested["k"] == nil, len(nested), ok)
}
