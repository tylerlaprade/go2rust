package main

import "fmt"

type cell struct {
	row, column uint8
	visited     bool
	name        string
}

type board struct {
	rows, columns uint8
	cells         [][]cell
	start         cell
	seen          []string
	marks         []int
}

type shelf struct {
	board board
	count int
}

func newBoard(rows, columns uint8) *board {
	b := board{rows: rows, columns: columns, seen: []string{"made"}, marks: make([]int, 2)}
	b.fill()
	b.start = cell{0, 1, true, "start"}
	b.cells[b.start.row][b.start.column] = b.start
	return &b
}

func (b *board) fill() {
	b.cells = make([][]cell, b.rows)
	for row := uint8(0); row < b.rows; row++ {
		b.cells[row] = make([]cell, b.columns)
		for column := uint8(0); column < b.columns; column++ {
			b.cells[row][column] = cell{row: row, column: column, name: fmt.Sprintf("%d-%d", row, column)}
		}
	}
}

func (c *cell) visit() bool {
	before := c.visited
	c.visited = true
	return before
}

func (b *board) note(word string) int {
	b.seen = append(b.seen, word, word+"!")
	b.marks[0]++
	b.marks[1] += len(word)
	return len(b.seen)
}

func (b *board) size() int { return len(b.cells) * len(b.cells[0]) }

func total(marks []int) int {
	sum := 0
	for _, n := range marks {
		sum += n
	}
	return sum
}

func names(row []cell) string {
	text := ""
	for _, c := range row {
		text += c.name + " "
	}
	return text
}

func (b *board) show() {
	for i, row := range b.cells {
		visited := 0
		for _, c := range row {
			if c.visited {
				visited++
			}
		}
		fmt.Println(i, names(row), visited)
	}
	for i := range b.seen {
		fmt.Print(b.seen[i], ",")
	}
	fmt.Println(len(b.seen), total(b.marks))
}

func (b *board) forget() { b.seen = []string{} }

func (b *board) grow() {
	for i := 0; i < len(b.marks); i++ {
		if len(b.marks) < 5 {
			b.marks = append(b.marks, b.marks[i]+1)
		}
	}
}

func main() {
	b := newBoard(2, 3)
	b.show()
	fmt.Println(b.cells[0][2].visit(), b.size())
	fmt.Println(b.cells[0][2].visit())
	b.cells[1][0].name += "+"
	b.cells[1] = append(b.cells[1], cell{name: "last"})
	fmt.Println(b.note("one"))
	fmt.Println(b.note(b.seen[1]))
	b.show()
	b.forget()
	b.grow()
	b.show()
	s := shelf{board: board{marks: []int{7, 0}}}
	s.board.note("inner")
	s.count += len(s.board.seen)
	fmt.Println(s.count, len(s.board.cells), s.board.seen[1])
}
