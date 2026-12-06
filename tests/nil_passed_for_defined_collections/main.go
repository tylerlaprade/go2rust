// nil passed for a parameter of a defined slice or map type is that type's
// nil value, which has methods: z.size() on a nat parameter given nil
// counts 0, as it does in Go, where it panicked on a missing receiver.
package main

import "fmt"

type nat []int
type tbl map[string]int

func (z nat) size() int         { return len(z) }
func (t tbl) has(k string) bool { _, ok := t[k]; return ok }
func (z nat) setWord(x int) nat {
	if x == 0 {
		return z[:0]
	}
	z = append(z[:0], x)
	return z
}

func (z nat) div(z2, u nat) (q, r nat) {
	r = z2.setWord(len(u))
	q = z.setWord(0)
	return
}

func f(z nat, t tbl) (int, bool, bool) { return z.size(), t.has("a"), z == nil }

func main() {
	fmt.Println(f(nil, nil))
	g := func(z nat) int { return z.size() + 1 }
	fmt.Println(g(nil))
	var z nat
	q, r := z.div(nil, nat{1, 2})
	fmt.Println(q, r, len(q), len(r))
	fmt.Println(nat(nil).setWord(3))
}
