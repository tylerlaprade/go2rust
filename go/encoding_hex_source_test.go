package main

import (
	"os"
	"path/filepath"
	"strings"
	"testing"
)

// encoding/hex is translated from source by default, so hex.Dump is Go's,
// not a stub that panics.
func TestEncodingHexFromSource(t *testing.T) {
	dir := generateSourceIoProject(t, "example.com/hex-source", `package main

import (
	"encoding/hex"
	"fmt"
)

func main() {
	fmt.Print(hex.Dump([]byte("hi")))
}
`)
	if _, err := os.Stat(filepath.Join(dir, "vendor", "encoding_hex")); err != nil {
		t.Fatalf("encoding/hex was not translated from source: %v", err)
	}
	stubs := mustReadFile(t, filepath.Join(dir, "vendor", "go2rust_stdlib_stubs", "lib.rs"))
	if strings.Contains(stubs, "pub mod hex") {
		t.Fatal("encoding/hex should not be stubbed")
	}
}
