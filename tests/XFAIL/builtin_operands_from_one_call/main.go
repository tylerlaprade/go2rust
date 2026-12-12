// A builtin's operands may be one call's results: copy(f(a)),
// delete(h(m)) (Go's test/fixedbugs/issue15992.go). The translator
// crashed on them; it now says it has no rule.
package main

import "fmt"

func f(a []byte) ([]byte, []byte) { return a, []byte("abc") }

func g(a []byte) ([]byte, string) { return a, "xyz" }

func h(m map[int]int) (map[int]int, int) { return m, 0 }

func main() {
	a := []byte{1, 2, 3}
	n := copy(f(a))
	fmt.Println(n, a)
	n = copy(g(a))
	fmt.Println(n, string(a))
	m := map[int]int{0: 0, 1: 1}
	delete(h(m))
	fmt.Println(len(m))
}
