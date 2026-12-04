package main

import (
	"bytes"
	"fmt"
	"io"
	"os"
	"strings"
)

type counter struct {
	strings.Builder
	n int
}

type plain struct{ buf []byte }

func (p *plain) Write(b []byte) (int, error) {
	p.buf = append(p.buf, b...)
	return len(b), nil
}

func emit(w io.Writer, s string) {
	if sw, ok := w.(io.StringWriter); ok {
		sw.WriteString("[fast] " + s + "\n")
		return
	}
	fmt.Fprint(w, "[slow] "+s+"\n")
}

func main() {
	var b bytes.Buffer
	emit(&b, "buffer")
	var sb strings.Builder
	emit(&sb, "builder")
	c := &counter{}
	emit(c, "counter")
	p := &plain{}
	emit(p, "plain")
	fmt.Print(b.String(), sb.String(), c.String(), string(p.buf))
	io.WriteString(os.Stdout, "direct\n")
	emit(os.Stdout, "stdout")
}
