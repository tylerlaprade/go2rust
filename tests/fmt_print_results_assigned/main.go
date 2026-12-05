package main

import (
	"bytes"
	"fmt"
	"io"
	"os"
	"strings"
)

// n, err = fmt.Fprintf(w, ...) assigns the byte count and the error to
// variables declared before, for a print to the terminal, to a
// strings.Builder or bytes.Buffer, and to a writer of the program's own.

type counter struct{ n int }

func (c *counter) Write(p []byte) (int, error) {
	c.n += len(p)
	return len(p), nil
}

func emit(w io.Writer, s string) (int, error) {
	var n int
	var err error
	n, err = fmt.Fprintf(w, "<%s>", s)
	return n, err
}

func main() {
	var n int
	var err error
	n, err = fmt.Println("a")
	fmt.Println(n, err)
	n, err = fmt.Printf("%d\n", 12)
	fmt.Println(n, err)
	n, err = fmt.Print("xyz\n")
	fmt.Println(n, err)
	n, err = fmt.Fprintf(os.Stdout, "%s\n", "out")
	fmt.Println(n, err)
	n, err = fmt.Fprintln(os.Stderr, "err")
	fmt.Println(n, err)
	var sb strings.Builder
	n, err = fmt.Fprintf(&sb, "%d-%d", 1, 2)
	fmt.Println(n, err, sb.String())
	n, err = fmt.Fprint(&sb, "q")
	fmt.Println(n, err, sb.String())
	var buf bytes.Buffer
	n, err = fmt.Fprintln(&buf, "buffered", 1)
	fmt.Println(n, err, buf.Len())
	c := &counter{}
	n, err = fmt.Fprintf(c, "%05d", 42)
	fmt.Println(n, err, c.n)
	n, err = emit(&sb, "e")
	fmt.Println(n, err, sb.String())
	total := 0
	for i := 0; i < 2; i++ {
		var k int
		k, err = fmt.Print(i, " ")
		total += k
	}
	fmt.Println(total, err)
}
