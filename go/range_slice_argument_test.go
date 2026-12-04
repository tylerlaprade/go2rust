package main

import (
	"path/filepath"
	"strings"
	"testing"
)

// A range variable over a [][]byte holds each slice bare, as the element
// is: passed to a function of a package translated from source, such as
// bytes.NewReader, it takes a cell of its own, as it does for a function
// of the program.
func TestRangeSliceValueArgumentGetsACell(t *testing.T) {
	dir := generateSourceIoProject(t, "example.com/range-slice-argument", `package main

import (
	"bytes"
	"fmt"
)

func main() {
	all := [][]byte{{1}, {2, 3}}
	for _, data := range all {
		fmt.Println(bytes.NewReader(data).Len())
	}
}
`)
	mainRS := mustReadFile(t, filepath.Join(dir, "main.rs"))
	if !strings.Contains(mainRS, "bytes::new_reader(Rc::new(RefCell::new(Some(data.clone()))))") && !strings.Contains(mainRS, "bytes::new_reader(Arc::new(GoCell::new(Some(data.clone()))))") {
		t.Fatalf("the range value should get a cell of its own:\n%s", mainRS)
	}
}
