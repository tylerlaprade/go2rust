// A rune literal gives a constant of another integer type its value:
// Wall Cell = '#' with type Cell byte, 'a' + iota, and uint16 or int64
// constants spelled as runes. []Cell(s) has a Cell for each byte of s.
package main

import (
	"fmt"
	"sync"
)

type Cell byte

const (
	Empty Cell = '.'
	Wall  Cell = '#'
	Gold  Cell = '$'
)

type Letter uint16

const (
	A Letter = 'a' + iota
	B
	C
)

const Wide int64 = 'é' * 1000
const Shifted uint32 = 'z' << 8

func classify(c Cell) string {
	switch c {
	case Wall:
		return "wall"
	case Gold:
		return "gold"
	case Empty:
		return "empty"
	}
	return "unknown"
}

func main() {
	const Local Cell = '@'
	row := []Cell("#.$@")
	for _, c := range row {
		fmt.Print(classify(c), " ")
	}
	fmt.Println(Local == row[3], byte(Wall), string(rune(Gold)))
	counts := map[Cell]int{}
	for _, c := range []byte("..#$$#.") {
		counts[Cell(c)]++
	}
	fmt.Println(counts[Empty], counts[Wall], counts[Gold])
	fmt.Println(A, B, C, Wide, Shifted, string(rune(C)))
	fmt.Printf("%c %c %d %T\n", Wall, B, Gold, Empty)

	var mu sync.Mutex
	var wg sync.WaitGroup
	total := map[Cell]int{}
	for _, line := range []string{"#..$", "$$#."} {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for _, c := range []Cell(line) {
				mu.Lock()
				total[c]++
				mu.Unlock()
			}
		}()
	}
	wg.Wait()
	fmt.Println(total[Wall], total[Gold], total[Empty])
}
