package main

import (
	"os"
	"path/filepath"
	"strings"
	"testing"
)

// encoding/base64, encoding/binary and path are translated from source by
// default, so base64's encoders, binary's byte orders and path.Join are
// Go's, not stubs that panic.
func TestBase64BinaryAndPathFromSource(t *testing.T) {
	dir := generateSourceIoProject(t, "example.com/b64-source", `package main

import (
	"encoding/base64"
	"encoding/binary"
	"fmt"
	"path"
)

func main() {
	buf := make([]byte, 4)
	binary.BigEndian.PutUint32(buf, 7)
	fmt.Println(base64.StdEncoding.EncodeToString(buf), path.Join("a", "b"))
}
`)
	for _, crate := range []string{"encoding_base64", "encoding_binary", "path"} {
		if _, err := os.Stat(filepath.Join(dir, "vendor", crate)); err != nil {
			t.Fatalf("%s was not translated from source: %v", crate, err)
		}
	}
	stubs := mustReadFile(t, filepath.Join(dir, "vendor", "go2rust_stdlib_stubs", "lib.rs"))
	for _, stub := range []string{"pub mod base64", "pub mod binary", "binary_bigEndian"} {
		if strings.Contains(stubs, stub) {
			t.Fatalf("%q should not be stubbed", stub)
		}
	}
}

// A stdlib package translated from source that calls reflect.Type's methods
// and reads reflect.StructField's fields, as encoding/binary's Write does,
// gets them as stubs, so the package compiles (#605).
func TestSourceStdlibReflectTypeMethodsAreStubbed(t *testing.T) {
	dir := generateSourceIoProject(t, "example.com/binary-reflect", `package main

import (
	"bytes"
	"encoding/binary"
	"fmt"
)

type header struct{ Magic uint16 }

func main() {
	var w bytes.Buffer
	fmt.Println(binary.Write(&w, binary.LittleEndian, header{1}), binary.Size(header{}))
}
`)
	stubs := mustReadFile(t, filepath.Join(dir, "vendor", "go2rust_stdlib_stubs", "lib.rs"))
	for _, want := range []string{"pub fn elem(&self)", "pub fn num_field(&self)", "pub struct reflect_StructField {"} {
		if !strings.Contains(stubs, want) {
			t.Fatalf("expected %q in the stub crate:\n%s", want, stubs)
		}
	}
}
