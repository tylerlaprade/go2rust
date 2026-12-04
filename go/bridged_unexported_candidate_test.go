package main

import (
	"path/filepath"
	"strings"
	"testing"
)

// An assertion of an io.Writer to io.StringWriter tries the types that can
// be in the box. fmt's pp and os's fileWithoutReadFrom are unexported types
// of bridged packages, which the program never holds and whose stubs have
// no StringWriter impl: they built as candidates and failed (#627).
// *os.File, exported, stays one.
func TestAssertionSkipsBridgedUnexportedTypes(t *testing.T) {
	dir := generateSourceIoProject(t, "example.com/string-writer", `package main

import (
	"fmt"
	"io"
	"os"
)

func emit(w io.Writer, s string) {
	if sw, ok := w.(io.StringWriter); ok {
		sw.WriteString(s)
		return
	}
	fmt.Fprint(w, s)
}

func main() { emit(os.Stdout, "hi\n") }
`)
	mainRS := mustReadFile(t, filepath.Join(dir, "main.rs"))
	for _, skipped := range []string{"downcast_ref::<fmt_pp>", "downcast_ref::<os_fileWithoutReadFrom>", "downcast_ref::<os_fileWithoutWriteTo>"} {
		if strings.Contains(mainRS, skipped) {
			t.Fatalf("a bridged unexported type should be no candidate (%s):\n%s", skipped, mainRS)
		}
	}
	if !strings.Contains(mainRS, "downcast_ref::<os_File>") {
		t.Fatalf("*os.File should stay a candidate:\n%s", mainRS)
	}
}
