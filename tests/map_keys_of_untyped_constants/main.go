// An untyped constant used as a map key has the map's key type, as
// text/scanner's EOF, an untyped int, is a rune key of its token names.
package main

import "fmt"

const (
	EOF = -(iota + 1)
	Ident
	Int
)

const Space = ' '
const Big = 1 << 20

var names = map[rune]string{
	EOF:   "EOF",
	Ident: "Ident",
	Int:   "Int",
	Space: "Space",
}

type Kind uint8

func main() {
	fmt.Println(names[EOF], names[-2], names[' '], len(names))
	local := map[int32]bool{EOF: true, Big: false}
	fmt.Println(local[-1], local[1<<20], len(local))
	kinds := map[Kind]string{Ident + 3: "one", 2: "two"}
	fmt.Println(kinds[1], kinds[2])
	bytes := map[byte]int{Space: 32}
	fmt.Println(bytes[' '])
	names[Int] = "Integer"
	_, ok := names[Ident]
	delete(names, EOF)
	_, gone := names[EOF]
	counts := map[int32]int{}
	counts[EOF]++
	counts[Ident] += 2
	fmt.Println(names[Int], ok, gone, len(names), counts)
}
