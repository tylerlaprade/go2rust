// A struct embedding io.Writer is an io.Writer: Fprintf on it and its
// promoted Write call the writer it holds, and a reader embedding io.Reader
// overrides Read and calls the embedded one.
package main

import (
	"fmt"
	"io"
	"os"
	"strings"
)

type Logger struct {
	io.Writer
	prefix string
}

func (l Logger) Log(msg string) { fmt.Fprintf(l, "%s%s\n", l.prefix, msg) }

type countingReader struct {
	io.Reader
	n int
}

func (c *countingReader) Read(p []byte) (int, error) {
	n, err := c.Reader.Read(p)
	c.n += n
	return n, err
}

func main() {
	var sb strings.Builder
	l := Logger{&sb, "> "}
	l.Log("hello")
	l.Write([]byte("raw\n"))
	fmt.Print(sb.String())
	l2 := Logger{os.Stdout, "# "}
	l2.Log("to stdout")
	cr := &countingReader{Reader: strings.NewReader("some text here")}
	data, err := io.ReadAll(cr)
	fmt.Println(string(data), err, cr.n)
}
