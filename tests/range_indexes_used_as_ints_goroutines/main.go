package main

import (
	"fmt"
	"sync"
)

// A range index is a Go int: x := i, var x int = i, ch <- i and the rest
// use it as one.
type P struct{ X, Y int }

type Row [3]int

func rows() [][]int { return [][]int{{1, 2}, {3}} }

func twice(n int) int { return n * 2 }

func idx(xs []string) []int {
	var out []int
	for i := range xs {
		out = append(out, i)
	}
	return out
}

func last(xs []string) int {
	for i := range xs {
		if i == len(xs)-1 {
			return i
		}
	}
	return -1
}

func main() {
	words := []string{"a", "b", "c"}
	m := map[string]int{}
	var ps []P
	ch := make(chan int, 3)
	total := 0
	var arr [3]int
	for i, w := range words {
		m[w] = i
		ps = append(ps, P{X: i, Y: twice(i)})
		ch <- i
		total += i
		arr[i] = i * i
		var j int
		j = i
		k := i + j
		var at int = i
		var any interface{} = i
		fmt.Print(k, at, any, " ")
	}
	close(ch)
	for v := range ch {
		total += v
	}
	fmt.Println(m, ps, total, arr, idx(words), last(words))
	f := func(n int) int { return n + 1 }
	for i := range 3 {
		fmt.Print(f(i), " ")
	}
	fmt.Println(fmt.Sprintf("%d|%v", len(words)-1, []int{0, 1}))
	forms()
	spawned()
}

func spawned() {
	words := []string{"a", "b", "c"}
	results := make([]int, len(words))
	ch := make(chan int, len(words))
	var wg sync.WaitGroup
	for i := range words {
		wg.Add(1)
		go func() {
			defer wg.Done()
			at := i
			var n int = i
			results[i] = at*10 + n
			ch <- i
		}()
	}
	wg.Wait()
	close(ch)
	sum := 0
	for v := range ch {
		sum += v
	}
	fmt.Println(results, sum)
}

func forms() {
	s := "héllo"
	for i, r := range s {
		j := i
		fmt.Print(j, string(r), " ")
	}
	for i := range s {
		fmt.Print(i*2, " ")
	}
	fmt.Println()
	var arr Row
	for i := range arr {
		arr[i] = i * i
	}
	p := &arr
	for i, v := range p {
		fmt.Print(i, v, " ")
	}
	for i, r := range rows() {
		for j, v := range r {
			k := i*10 + j
			fmt.Print(k, ":", v, " ")
		}
	}
	fmt.Println()
outer:
	for i, w := range []string{"a", "b", "c", "d"} {
		switch {
		case i == 1:
			continue outer
		case w == "d":
			break outer
		}
		n := i
		n += 100
		fmt.Print(n, w, " ")
	}
	idx := -1
	for i, w := range []string{"x", "y"} {
		if w == "y" {
			idx = i
		}
	}
	m := map[int]string{}
	for i, w := range []string{"p", "q"} {
		m[i] = w
		i := i * 3
		_ = i
	}
	fmt.Println(idx, m)
	for i := range 3 {
		x := i
		fmt.Print(x, " ")
	}
	var bs []byte = []byte("ab")
	for i, b := range bs {
		var at int = i
		fmt.Print(at, b, " ")
	}
	fmt.Println()
	total := 0
	for i, v := range []float64{1.5, 2.5} {
		total += i
		if v > 2 {
			goto done
		}
	}
done:
	fmt.Println(total)
}
