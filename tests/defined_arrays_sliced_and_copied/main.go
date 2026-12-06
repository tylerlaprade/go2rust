// A defined array type, type Hash [8]byte, sliced and copied into: h[:]
// and h[lo:hi] share h's elements, as a slice of an array does, whether h
// is a variable, a field, a pointer's pointee, a receiver or a package
// variable, and copy(h[:], src) writes into h.
package main

import "fmt"

type Hash [8]byte

func (h Hash) String() string { return fmt.Sprintf("%x", h[:4]) }

func (h *Hash) SetPrefix(p string) int { return copy(h[:], p) }

func (h Hash) Tail() []byte { return h[6:] }

type Record struct {
	ID  Hash
	Tag string
}

var Zero Hash

func sum(data string) Hash {
	var full [16]byte
	for i := range full {
		full[i] = byte(i*31) ^ data[i%len(data)]
	}
	var h Hash
	copy(h[:], full[:])
	return h
}

func main() {
	var h Hash
	n := copy(h[:], "ab")
	s := h[2:5]
	s[0] = 'c'
	s[2] = 'e'
	fmt.Println(n, h, h[:3], len(s), cap(s))

	r := Record{Tag: "x"}
	copy(r.ID[1:], []byte{1, 2})
	view := r.ID[:]
	view[0] = 9
	fmt.Println(r.ID[:4], r)

	p := &Hash{}
	p.SetPrefix("xyz")
	(*p)[3] = 'w'
	copy(p[4:], "!")
	fmt.Println(p[:5], p.Tail(), *p)

	copy(Zero[6:], "zz")
	fmt.Println(Zero.Tail(), Zero[:])

	a, b := sum("a"), sum("a")
	seen := map[Hash]int{a: 1}
	seen[b]++
	fmt.Println(a, a == b, seen[sum("a")], len(seen))
	c := a
	copy(c[:], "!!")
	fmt.Println(a[:2], c[:2])
}
