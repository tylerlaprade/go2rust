// A range variable over a slice of slices is a slice like any other when
// it is passed to a function of a package translated from source, such as
// bytes.NewReader or strings.Join, as it is when passed to the program's
// own functions.
package main

import (
	"bufio"
	"bytes"
	"fmt"
	"strings"
)

func total(b []byte) int {
	n := 0
	for _, x := range b {
		n += int(x)
	}
	return n
}

func main() {
	chunks := [][]byte{[]byte("one two\nthree"), {}, []byte("four")}
	for i, data := range chunks {
		sc := bufio.NewScanner(bytes.NewReader(data))
		sc.Split(bufio.ScanWords)
		var words []string
		for sc.Scan() {
			words = append(words, sc.Text())
		}
		fmt.Println(i, bytes.NewReader(data).Len(), words, total(data), bytes.Count(data, []byte("o")))
	}
	rows := [][]string{{"a", "b"}, nil, {"c"}}
	for _, parts := range rows {
		fmt.Printf("%q %d\n", strings.Join(parts, "-"), len(parts))
	}
}
