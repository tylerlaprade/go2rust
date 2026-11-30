// A type defined over another defined array, slice or map type holds what
// that type holds, the array's, the slice's or the map's cell, and converts
// to and from it: an array by copying it, a slice or a map by sharing it
// (#393).
package main

import "fmt"

type row [2]int

type copied row

type names []string

type moreNames names

type counts map[string]int

type moreCounts counts

type pageBits [2]uint64

func (b *pageBits) set(i uint) { b[i/64] |= 1 << (i % 64) }

func (b *pageBits) get(i uint) uint { return uint((b[i/64] >> (i % 64)) & 1) }

// pallocBits uses pageBits' methods through a pointer conversion, which
// shares its array, as the runtime's does.
type pallocBits pageBits

func (b *pallocBits) mark(i uint) { (*pageBits)(b).set(i) }

func (b *pallocBits) has(i uint) bool { return (*pageBits)(b).get(i) == 1 }

type bitsHolder struct{ Bits pallocBits }

type cell struct{ N int }

type cells [1]cell

type moreCells cells

func main() {
	c := copied{1, 2}
	c[1] = 5
	fmt.Println(c, len(c))
	r := row(c)
	r[0] = 9
	fmt.Println(r, c)
	n := moreNames{"a"}
	n = append(n, "b")
	fmt.Println(n, len(n), names(n))
	m := moreCounts{"x": 1}
	m["y"] = 2
	cm := counts(m)
	cm["z"] = 3
	fmt.Println(m, len(m), cm["y"])
	var p pallocBits
	p.mark(3)
	p.mark(70)
	fmt.Println(p.has(3), p.has(4), p.has(70), p, p[1])
	h := &bitsHolder{}
	h.Bits.mark(1)
	fmt.Println(h.Bits[0], h.Bits)
	q := pageBits(p)
	q.set(5)
	fmt.Println(q, p)
	// A conversion copies each struct element.
	a := cells{{1}}
	b := moreCells(a)
	b[0].N = 9
	fmt.Println(a, b)
	// A pointer conversion shares the array, and a nil pointer converts
	// to nil without reading through it.
	pp := &p
	qp := (*pageBits)(pp)
	qp.set(9)
	fmt.Println(p.has(9))
	// Two conversions of one pointer, and a conversion back, are the same
	// pointer.
	rp := (*pageBits)(pp)
	fmt.Println(qp == rp, (*pallocBits)(qp) == pp, qp == &q)
	var np *pallocBits
	fmt.Println((*pageBits)(np) == nil)
}
