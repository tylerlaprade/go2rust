package main

import "fmt"

type square struct {
	row, column uint8
	visited     bool
	parent      *square
}

type board struct {
	size    uint8
	squares [][]square
	start   square
}

func newBoard(size uint8) *board {
	b := board{size: size}
	b.fill()
	b.start = square{0, 0, true, nil}
	b.squares[b.start.row][b.start.column] = b.start
	return &b
}

func (b *board) fill() {
	b.squares = make([][]square, b.size)
	for row := uint8(0); row < b.size; row++ {
		b.squares[row] = make([]square, b.size)
		for column := uint8(0); column < b.size; column++ {
			b.squares[row][column] = square{row: row, column: column}
		}
	}
}

func (b *board) near(s *square) []*square {
	var found []*square
	if s.column+1 < b.size {
		found = append(found, &b.squares[s.row][s.column+1])
	}
	if s.row+1 < b.size {
		found = append(found, &b.squares[s.row+1][s.column])
	}
	return found
}

func (b *board) walk() *square {
	stack := []square{b.start}
	for len(stack) > 0 {
		current := stack[len(stack)-1]
		stack = stack[:len(stack)-1]
		if current.row == b.size-1 && current.column == b.size-1 {
			return &current
		}
		for _, next := range b.near(&current) {
			if next.visited {
				continue
			}
			next.visited = true
			next.parent = &current
			stack = append(stack, *next)
		}
	}
	return nil
}

func main() {
	b := newBoard(4)
	end := b.walk()
	if end == nil {
		fmt.Println("no way through")
		return
	}
	for end.parent != nil {
		fmt.Println(end.row, end.column, b.squares[end.row][end.column].visited)
		end = end.parent
	}
	fmt.Println(end.row, end.column)
}
