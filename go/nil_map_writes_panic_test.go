package main

import (
	"strings"
	"testing"
)

// A write to a map that arrived as a parameter can find it nil, as a
// local's can, and panics with Go's message (#350).
func TestNilMapParameterWritePanicsWithGoMessage(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

func write(m map[string]int) {
	m["a"] = 1
	m["b"]++
}

func main() {
	write(nil)
}
`)
	body := rust[strings.Index(rust, "fn write("):]
	body = body[:strings.Index(body, "\n}\n")]
	if strings.Count(body, `panic!("assignment to entry in nil map")`) != 2 {
		t.Fatalf("each write to a parameter map should panic with Go's nil-map message:\n%s", body)
	}
}
