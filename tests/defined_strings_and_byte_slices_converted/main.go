// Conversions between a defined string type and byte or rune slices,
// defined or not: []byte(n), []rune(n), Bytes(n), Name(b) and Name(r).
package main

import "fmt"

type Name string
type Bytes []byte
type Runes []rune

func greet(n Name) []byte { return []byte("hi " + n) }

func main() {
	n := Name("bób")
	b := []byte(n)
	r := []rune(n)
	bb := Bytes("xy")
	bs := Bytes(n)
	rs := Runes(n)
	fmt.Println(b, r, bb, bs, rs)
	fmt.Println(string(bb), Name(bb), Name(rs), Name(b), Name(r), len(Bytes(Name(""))) == 0, Bytes(Name("")) == nil)
	fmt.Println(string(greet(n)), len([]rune(Name("héllo"))))
	b[0] = 'B'
	fmt.Println(n, Name(b))
}
