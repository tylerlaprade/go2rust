// A nil slice of a defined slice type stays nil when it is resliced, as an
// unnamed slice does: n[:0] of a nil nat == nil, and z[:0] returned by a
// method on a nil receiver is nil too.
package main

import "fmt"

type nat []int

func (z nat) clear() nat { return z[:0] }

func main() {
	var s []int
	fmt.Println(s[:0] == nil, s[0:] == nil)
	var n nat
	m := n[:0]
	fmt.Println(m == nil, n[:] == nil, n.clear() == nil, m != nil)
	full := nat{1, 2}
	fmt.Println(full[:0] == nil, full.clear() != nil, len(full.clear()))
}
