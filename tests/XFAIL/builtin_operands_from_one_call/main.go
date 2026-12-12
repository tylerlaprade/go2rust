// A builtin's operands may be one call's results: copy(f(a)),
// delete(h(m)) (Go's test/fixedbugs/issue15992.go), complex(parts()),
// each run in Go's order among the statement's other calls.
package main

import "fmt"

func f(a []byte) ([]byte, []byte) { return a, []byte("abc") }

func g(a []byte) ([]byte, string) { return a, "xyz" }

func h(m map[int]int) (map[int]int, int) { return m, 0 }

func say(s string) string {
	fmt.Println(s)
	return s
}

func parts() (float64, float64) {
	fmt.Println("parts")
	return 1, 2
}

func grow() ([]int, int) {
	fmt.Println("grow")
	return []int{1}, 2
}

func main() {
	a := []byte{1, 2, 3}
	n := copy(f(a))
	fmt.Println(n, a)
	n = copy(g(a))
	fmt.Println(n, string(a))
	m := map[int]int{0: 0, 1: 1}
	delete(h(m))
	fmt.Println(len(m))
	fmt.Println(say("first"), complex(parts()), say("last"))
	defer fmt.Println("deferred", append(grow()))
	fmt.Println("before return")
}
