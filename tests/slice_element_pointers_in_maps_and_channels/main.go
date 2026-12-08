package main

import "fmt"

type Item struct {
	Name string
	Qty  int
}

type Store struct {
	stock map[string]*Item
	top   *Item
	list  []*Item
}

type Pair struct {
	a, b *Item
}

func main() {
	items := []Item{{"a", 1}, {"b", 2}, {"c", 3}}
	st := &Store{stock: map[string]*Item{}}
	for i := range items {
		st.stock[items[i].Name] = &items[i]
	}
	st.stock["a"].Qty += 10
	fmt.Println(items[0].Qty, st.stock["b"].Qty)

	st2 := Store{stock: map[string]*Item{"c": &items[2]}, top: &items[1]}
	st2.stock["c"].Qty *= 2
	st2.top.Qty--
	fmt.Println(items[1].Qty, items[2].Qty)

	p := Pair{&items[0], &items[2]}
	p.a.Qty = 100
	fmt.Println(items[0].Qty, p.b.Qty)

	ch := make(chan *Item, 1)
	ch <- &items[1]
	got := <-ch
	got.Qty = 50
	fmt.Println(items[1].Qty)

	st3 := Store{list: []*Item{&items[0], &items[2]}, stock: map[string]*Item{}}
	st3.list[1].Qty++
	e := &items[1]
	st3.stock["e"] = e
	ch <- e
	(<-ch).Qty += 3
	st3.stock["e"].Qty += 4
	fmt.Println(items[1].Qty, items[2].Qty, len(st3.list))
	for k, v := range st.stock {
		if k == "c" {
			fmt.Println(k, v.Name, v.Qty)
		}
	}
}
