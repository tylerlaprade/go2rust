package main

import (
	"fmt"
	"sync"
)

type counter struct{ n int }

func (c *counter) add(by int) *counter {
	c.n += by
	return c
}

type big struct{ cells [4000]int }

var atStart = func() (read []func() int) {
	for i := 0; i < 3; i++ {
		read = append(read, func() int { return i })
	}
	return read
}()

func show(what string, read []func() int) {
	fmt.Print(what, ":")
	for _, f := range read {
		fmt.Print(" ", f())
	}
	fmt.Println()
}

func clauses() {
	var read []func() int
	for i := 0; i < 3; i++ {
		read = append(read, func() int { return i })
	}
	show("closures", read)

	read = nil
	for i := 0; i < 6; i++ {
		read = append(read, func() int { i++; return i })
		i++
	}
	show("closures that assign", read)

	var at []*int
	for i, j := 0, 10; i < j; i, j = i+1, j-3 {
		at = append(at, &i, &j)
	}
	fmt.Println("pointers:", at[0] == at[2], at[1] == at[3], *at[0], *at[1])

	read = nil
	for i := 0; i < 3; i, read = i+1, append(read, func() int { return i }) {
	}
	show("closures of the post statement", read)

	read = nil
	last := func(p *int) int { read = append(read, func() int { return *p }); return 3 }
	for i := 0; i < last(&i); i++ {
	}
	show("pointers of the condition", read)

	read = nil
	for i := 0; i < 3; i++ {
		i := i
		read = append(read, func() int { return i })
	}
	show("copies", read)
}

func ranges() {
	var at []*int
	var read []func() int
	for i, v := range []int{5, 6, 7} {
		at = append(at, &i, &v)
		read = append(read, func() int { return 10*i + v })
	}
	fmt.Println("slice:", at[0] == at[2], at[1] == at[3], *at[0], *at[1])
	show("slice", read)

	read = nil
	for _, v := range [3]int{1, 2, 3} {
		read = append(read, func() int { return v })
	}
	show("array", read)

	read = nil
	array := [3]int{1, 2, 3}
	for i, v := range &array {
		array[2] = 9
		read = append(read, func() int { return 10*i + v })
	}
	show("pointer to an array", read)

	read = nil
	for i, r := range "aé" {
		read = append(read, func() int { return 1000*i + int(r) })
	}
	show("string", read)

	read = nil
	for k, v := range map[int]int{4: 5} {
		k++
		read = append(read, func() int { return 10*k + v })
	}
	show("map", read)

	read = nil
	ch := make(chan int, 3)
	ch <- 1
	ch <- 2
	ch <- 3
	close(ch)
	for v := range ch {
		read = append(read, func() int { return v })
	}
	show("channel", read)

	read = nil
	v := []int{7, 8}
	for _, v := range v {
		read = append(read, func() int { return v })
	}
	show("a name used twice", read)
	fmt.Println(v)

	var counters []*counter
	for _, c := range []counter{{1}, {2}, {3}} {
		counters = append(counters, c.add(10))
	}
	fmt.Println("methods:", *counters[0], *counters[1], *counters[2])

	var bigs []*big
	for _, b := range []big{{[4000]int{1}}, {[4000]int{2}}} {
		bigs = append(bigs, &b)
	}
	fmt.Println("large values:", bigs[0] == bigs[1], bigs[0].cells[0])

	read = nil
	for i, v := range []int{} {
		read = append(read, func() int { return i + v })
	}
	show("nothing", read)
}

func deferred() {
	for i := 0; i < 3; i++ {
		defer func() { fmt.Println("deferred:", i) }()
	}
	for _, s := range []string{"a", "b"} {
		defer func() { fmt.Println("deferred:", s) }()
		defer fmt.Println("argument:", s)
	}
}

func goroutines() {
	var wait sync.WaitGroup
	open := make(chan bool)
	sums := make([]int, 6)
	for i := 0; i < 3; i++ {
		wait.Add(1)
		go func(at int) {
			defer wait.Done()
			<-open
			sums[at] = i
		}(i)
	}
	for i, v := range []int{7, 8, 9} {
		wait.Add(1)
		go func(at int) {
			defer wait.Done()
			<-open
			sums[at] = 10*i + v
		}(3 + i)
	}
	close(open)
	wait.Wait()
	fmt.Println("goroutines:", sums)
}

func jumps() {
	var read []func() int
outer:
	for i := 0; i < 3; i++ {
		for _, v := range []int{1, 2, 3} {
			read = append(read, func() int { return 10*i + v })
			if v == 2 {
				continue outer
			}
		}
	}
	show("labeled continue", read)

	read = nil
	again := 0
start:
	for i := 0; i < 2; i++ {
		read = append(read, func() int { return 10*again + i })
	}
	for _, v := range []int{again, again + 1} {
		read = append(read, func() int { return v })
	}
	if again++; again < 2 {
		goto start
	}
	show("goto around loops", read)

	read = nil
	for i := 0; i < 3; i++ {
		tries := 0
	retry:
		read = append(read, func() int { return 10*i + tries })
		if tries++; tries < 2 {
			goto retry
		}
	}
	show("goto in a loop", read)
}

func generic[T any](of []T) (at []*T) {
	for _, v := range of {
		at = append(at, &v)
	}
	return at
}

func main() {
	show("a package variable", atStart)
	clauses()
	ranges()
	deferred()
	goroutines()
	jumps()
	at := generic([]string{"x", "y"})
	fmt.Println("generic:", at[0] == at[1], *at[0])
	newer()
}
