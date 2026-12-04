package main

import (
	"path/filepath"
	"strings"
	"testing"
)

// A struct embedding io.Writer, an interface of a package translated from
// source, forwards Write on a copy of the interface value, which the
// trait's &mut self method can borrow; borrowing it through the field's
// guard didn't build.
func TestEmbeddedSourceInterfaceForwardsOnACopy(t *testing.T) {
	dir := generateSourceIoProject(t, "example.com/embedded-writer", `package main

import (
	"fmt"
	"io"
	"strings"
)

type Logger struct {
	io.Writer
	prefix string
}

func main() {
	var sb strings.Builder
	l := Logger{&sb, "> "}
	fmt.Fprintf(l, "%s%s\n", l.prefix, "hi")
	fmt.Print(sb.String())
}
`)
	mainRS := mustReadFile(t, filepath.Join(dir, "main.rs"))
	want := "let mut embedded_ref = { let __iface = (*embedded"
	if !strings.Contains(mainRS, want) {
		t.Fatalf("missing %q:\n%s", want, mainRS)
	}
}
