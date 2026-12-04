package main

import (
	"os"
	"path/filepath"
	"strings"
	"testing"
)

// hash/fnv, hash, internal/byteorder and unicode/utf16 are translated from
// source by default, so fnv.New32a and utf16.Encode are Go's, not stubs
// that panic.
func TestHashFnvAndUTF16FromSource(t *testing.T) {
	dir := generateSourceIoProject(t, "example.com/fnv-source", `package main

import (
	"fmt"
	"hash/fnv"
	"unicode/utf16"
)

func main() {
	h := fnv.New32a()
	h.Write([]byte("abc"))
	fmt.Println(h.Sum32(), utf16.Encode([]rune("a")))
}
`)
	for _, crate := range []string{"hash_fnv", "hash", "internal_byteorder", "unicode_utf16"} {
		if _, err := os.Stat(filepath.Join(dir, "vendor", crate)); err != nil {
			t.Fatalf("%s was not translated from source: %v", crate, err)
		}
	}
	stubs := mustReadFile(t, filepath.Join(dir, "vendor", "go2rust_stdlib_stubs", "lib.rs"))
	for _, stub := range []string{"pub mod fnv", "pub mod utf16"} {
		if strings.Contains(stubs, stub) {
			t.Fatalf("%q should not be stubbed", stub)
		}
	}
}
