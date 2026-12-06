// A default clause written before the cases runs only when no case
// matches, and fallthrough goes from a clause to the next one written, as
// encoding/ascii85's Encode unpacks the last bytes of its input and
// regexp/syntax parses an escape such as \t or \x41.
package main

import (
	"fmt"
	"regexp"
)

var calls []string

func val(name string, v int) int {
	calls = append(calls, name)
	return v
}

func unpack(src []byte) uint32 {
	var v uint32
	switch len(src) {
	default:
		v |= uint32(src[3])
		fallthrough
	case 3:
		v |= uint32(src[2]) << 8
		fallthrough
	case 2:
		v |= uint32(src[1]) << 16
		fallthrough
	case 1:
		v |= uint32(src[0]) << 24
	}
	return v
}

func classify(n int) string {
	s := ""
	switch {
	case n < 0:
		s += "neg "
		fallthrough
	default:
		s += "default "
		fallthrough
	case n == 0:
		s += "zero"
	}
	return s
}

func main() {
	for _, src := range [][]byte{{1, 2, 3, 4, 5}, {1, 2, 3}, {1, 2}, {1}} {
		fmt.Printf("%08x ", unpack(src))
	}
	fmt.Println()
	for _, n := range []int{-1, 0, 1} {
		fmt.Printf("%q ", classify(n))
	}
	fmt.Println()
	switch val("tag", 2) {
	default:
		fmt.Println("default")
	case val("a", 1):
		fmt.Println("a")
		fallthrough
	case val("b", 2):
		fmt.Println("b")
		fallthrough
	case val("c", 3):
		fmt.Println("c")
	}
	fmt.Println(calls)
	for _, p := range []string{`a\tb`, `\x41+`, `\101`, `\n$`, `\.\*`} {
		re, err := regexp.Compile(p)
		if err != nil {
			fmt.Println(p, "error:", err)
			continue
		}
		fmt.Printf("%s %q\n", p, re.FindString("xa\tb AAA A . .*\n"))
	}
}
