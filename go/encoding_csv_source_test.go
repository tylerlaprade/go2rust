package main

import (
	"os"
	"path/filepath"
	"strings"
	"testing"
)

// encoding/csv is translated from source by default, so csv.NewReader is
// Go's reader, not a stub that panics.
func TestEncodingCSVFromSource(t *testing.T) {
	dir := generateSourceIoProject(t, "example.com/csv-source", `package main

import (
	"encoding/csv"
	"fmt"
	"strings"
)

func main() {
	rows, err := csv.NewReader(strings.NewReader("a,b\n1,2\n")).ReadAll()
	fmt.Println(rows, err)
}
`)
	if _, err := os.Stat(filepath.Join(dir, "vendor", "encoding_csv")); err != nil {
		t.Fatalf("encoding/csv was not translated from source: %v", err)
	}
	stubs := mustReadFile(t, filepath.Join(dir, "vendor", "go2rust_stdlib_stubs", "lib.rs"))
	if strings.Contains(stubs, "pub mod csv") {
		t.Fatalf("encoding/csv should not be stubbed")
	}
}
