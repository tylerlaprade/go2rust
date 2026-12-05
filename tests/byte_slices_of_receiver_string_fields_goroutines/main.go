package main

import (
	"fmt"
	"io"
	"strings"
)

// In a method, []byte(w.prefix) and []rune(w.prefix) convert the string a
// field of the receiver holds: a writer that prefixes its lines, as an
// io.Writer that embeds another does. The field's cell was converted in
// place of its String, and the program did not build. The goroutine
// makes the program use thread-safe cells.

type config struct{ tag string }

type prefixWriter struct {
	io.Writer
	prefix string
	cfg    config
	lines  int
}

func (p *prefixWriter) Write(b []byte) (int, error) {
	p.lines++
	return p.Writer.Write(append([]byte(p.prefix), b...))
}

func (p prefixWriter) Widths() (int, int, int) {
	return len([]byte(p.prefix)), len([]rune(p.prefix)), len([]byte(p.cfg.tag))
}

func (p *prefixWriter) Tagged() string {
	b := []byte(p.cfg.tag)
	b = append(b, ':')
	r := []rune(p.prefix)
	return string(b) + string(r[0])
}

func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done
	var sb strings.Builder
	pw := &prefixWriter{Writer: &sb, prefix: "» ", cfg: config{"log"}}
	fmt.Fprintln(pw, "hello")
	fmt.Fprintf(pw, "n=%d\n", 3)
	io.WriteString(pw, "raw\n")
	fmt.Print(sb.String())
	fmt.Println(pw.lines)
	fmt.Println(pw.Widths())
	fmt.Println(pw.Tagged())
}
