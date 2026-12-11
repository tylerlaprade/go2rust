// Generic code indexes a type parameter whose core type is an array, to
// read and to write, as crypto/internal/fips140/mlkem does.
package main

import "fmt"

type ring [4]uint16

type poly [4]uint16

func add[T ~[4]uint16](a, b T) (s T) {
	for i := range s {
		s[i] = a[i] + b[i]
	}
	return s
}

func scale[T ~[4]uint16](p *T, k uint16) {
	for i := range len(*p) {
		(*p)[i] *= k
	}
}

func sum[T ~[4]uint16](a T) (n int) {
	for i := 0; i < len(a); i++ {
		n += int(a[i])
	}
	return n
}

func main() {
	r := add(ring{1, 2, 3, 4}, ring{10, 20, 30, 40})
	fmt.Println(r, sum(r))
	p := poly{1, 1, 2, 3}
	scale(&p, 3)
	fmt.Println(p, sum(p))
	defer func() { fmt.Println("recovered:", recover()) }()
	var q ring
	i := 4
	q[i%len(q)] = 7
	fmt.Println(q, add(q, ring{})[i-1])
	_ = sum(q) + int(q[i])
}
