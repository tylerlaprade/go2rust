// []byte(b) of a []byte is b itself: the result shares its array, and a
// nil one stays nil. A generic []byte(s) of B []byte | string is one once
// it is written for []byte.
package main

import "fmt"

type Raw []byte

func digits[B []byte | string](s B) int {
	n := 0
	for _, c := range []byte(s) {
		if c >= '0' && c <= '9' {
			n++
		}
	}
	return n
}

func main() {
	b := []byte("a1b2")
	c := []byte(b)
	c[0] = 'Z'
	c = append(c, '!')
	r := Raw("xy")
	d := []byte(r)
	d[1] = 'Q'
	var nilb []byte
	e := []byte(nilb)
	fmt.Println(string(b), string(c), string(r), string(d), e == nil, digits(b), digits("9x9"))
}
