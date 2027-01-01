package main

import "fmt"

type row struct {
	at, count int
	marks     []int
	fixed     [4]int
	cells     [][]int
}

func (r *row) step() int {
	r.at++
	r.count += 10
	return r.count
}

func step(r *row) int { return r.step() }

func (r *row) store() {
	r.fixed[r.at] = r.count
	r.at = 0
	r.marks[r.at] = r.count + 1
}

func (r *row) last() {
	r.cells[r.at][r.count-10] = r.at + r.count
	r.cells[r.at][0]++
	r.marks[r.at] += r.count
}

func main() {
	r := row{marks: make([]int, 4), cells: [][]int{{1, 2, 3}, {4, 5, 6}}}
	other := row{at: 1}
	r.marks[other.at] = other.step()
	fmt.Println(r.marks[0], r.marks[1], r.marks[2], other.at)
	r.marks[other.at] = step(&other)
	fmt.Println(r.marks[0], r.marks[1], r.marks[2], r.marks[3], other.at)
	r.fixed[other.at-3] = other.step()
	fmt.Println(r.fixed[0], r.fixed[1], other.at)
	list := []int{0, 0, 0, 0, 0, 0}
	list[other.at-4] = other.step()
	list[other.at] = other.at
	fmt.Println(list[0], list[1], list[5])
	i := 1
	list[i] = r.step()
	fmt.Println(list[1])
	other.at = 1
	list[other.at] += other.step()
	fmt.Println(list[1], list[2])
	r.store()
	r.last()
	r.at = 1
	r.last()
	for _, cells := range r.cells {
		fmt.Println(cells[0], cells[1], cells[2])
	}
	fmt.Println(r.fixed[1], r.marks[0], r.marks[1])
}
