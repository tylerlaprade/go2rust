// A variable declared in the body of a for loop, r, _, err :=
// br.ReadRune(), and another of the same name declared after the loop,
// r := strings.NewReader(...): the second is a variable of its own type,
// whose methods are called on it.
package main

import (
	"bufio"
	"fmt"
	"io"
	"strings"
)

func main() {
	br := bufio.NewReader(strings.NewReader("héllo"))
	var letters []string
	for {
		r, _, err := br.ReadRune()
		if err != nil {
			break
		}
		letters = append(letters, string(r))
	}
	fmt.Println(letters)
	r := strings.NewReader("0123456789")
	pos, err := r.Seek(5, io.SeekStart)
	fmt.Println(pos, err, r.Len())
	b, _ := r.ReadByte()
	fmt.Println(string(b), r.Len())

	for range 2 {
		n := 7
		_ = n
		break
	}
	n := strings.NewReplacer("a", "b")
	fmt.Println(n.Replace("banana"))
}
