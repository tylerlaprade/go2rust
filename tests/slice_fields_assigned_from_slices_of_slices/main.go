package main

import "fmt"

// A slice field assigned an element of a [][]T, a range value or an
// append's result shares its elements with it, as any slice assignment does.

type Inst struct {
	Op   int
	Rune []rune
}

type onePassInst struct {
	Inst
	Next []uint32
}

type prog struct {
	Inst []onePassInst
}

type row struct {
	cells []string
}

func main() {
	runes := [][]rune{{'a', 'b'}, {'c'}}
	p := &prog{Inst: make([]onePassInst, 2)}
	for i := range p.Inst {
		p.Inst[i].Inst.Rune = runes[i]
		p.Inst[i].Inst.Op = i + 1
	}
	runes[0][0] = 'z'
	fmt.Println(string(p.Inst[0].Rune), string(p.Inst[1].Rune), p.Inst[1].Op)

	var in Inst
	in.Rune = runes[1]
	x := &onePassInst{}
	x.Inst.Rune = runes[0]
	x.Next = []uint32{uint32(len(x.Inst.Rune))}
	fmt.Println(string(in.Rune), string(x.Rune), x.Next)

	grid := [][]string{{"a", "b"}, {"c"}}
	rows := make([]row, 0, len(grid))
	for _, cells := range grid {
		var r row
		r.cells = cells
		rows = append(rows, r)
	}
	grid[1][0] = "C"
	var last row
	last.cells = append(grid[0], "d")
	fmt.Println(rows, last.cells, len(rows[0].cells))
}
