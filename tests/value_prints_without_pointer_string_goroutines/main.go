package main

import "fmt"

// Each type's String has a pointer receiver, so only a pointer to it
// prints through String; a value prints as itself (#467).
type Item struct{ N int }

func (i *Item) String() string { return fmt.Sprint("item", i.N) }

type Count int

func (c *Count) String() string { return fmt.Sprint("count", int(*c)) }

type Names []string

func (n *Names) String() string { return fmt.Sprint(len(*n), " names") }

type Shower interface{ String() string }

type pair struct{ I Item }

// A defined slice or array of *Item prints each through String.
type Items []*Item

type ItemPair [2]*Item

// Hits counts its String calls through the receiver: printing a value
// doesn't call it.
type Hits struct{ n int }

func (h *Hits) String() string {
	h.n++
	return fmt.Sprint("hits", h.n)
}

func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done
	items := []Item{{4}}
	fmt.Println(items, items[0])
	fmt.Println(&items[0])
	it := Item{5}
	fmt.Println(it, &it)
	fmt.Printf("%v %+v %v\n", it, it, &it)
	fmt.Println(any(it), any(&it))
	var s fmt.Stringer = &it
	fmt.Println(s)
	var sh Shower = &it
	fmt.Println(sh)
	ptrs := []*Item{&it}
	fmt.Println(ptrs)
	m := map[string]Item{"a": it}
	fmt.Println(m)
	c := Count(3)
	fmt.Println(c, &c)
	n := Names{"a", "b"}
	fmt.Println(n, &n)
	fmt.Println(pair{it})
	fmt.Println(fmt.Sprint(it), fmt.Sprintf("%s", &it))

	byName := map[string]*Item{"a": &it}
	fmt.Println(byName, []pair{{it}})
	vals := []any{it, &it}
	fmt.Println(vals, fmt.Sprintf("%v", ptrs))
	var x any = &it
	if st, ok := x.(fmt.Stringer); ok {
		fmt.Println("stringer", st)
	}
	x = it
	_, ok := x.(fmt.Stringer)
	fmt.Println(ok)
	h := Hits{}
	fmt.Println(h, h)
	fmt.Println(&h)
	fmt.Println(h)
	var list any = Items{&it, nil}
	var two any = ItemPair{&it}
	fmt.Println(list, two)
	fmt.Printf("%v %s\n", list, two)
}
