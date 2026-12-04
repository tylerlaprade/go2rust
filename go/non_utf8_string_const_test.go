package main

import (
	"strings"
	"testing"
)

// A string constant that is not valid UTF-8 is held as its bytes, so copy,
// append, []byte and slicing read those bytes rather than calling a String
// method on them.
func TestNonUTF8StringConstantIsReadAsBytes(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

const raw = "\xff\x00ab"

func main() {
	var buf [4]byte
	n := copy(buf[:], raw)
	out := append([]byte{}, raw...)
	fmt.Println(n, buf, out, []byte(raw), raw[2:])
}
`)
	for _, want := range []string{
		"let _src = RAW.to_vec();",
		"RAW.iter().cloned()",
		"String::from_utf8_lossy(&__s[__low..]).into_owned()",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("expected %q in:\n%s", want, rust)
		}
	}
	if strings.Contains(rust, "RAW.as_bytes()") {
		t.Fatalf("a byte constant has no as_bytes:\n%s", rust)
	}
}
