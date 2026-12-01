package main

import (
	"strings"
	"testing"
)

func TestLookupInDefinedMapConversionReadsTheHandle(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type counts map[string]int

type moreCounts counts

func main() {
	m := moreCounts{"y": 2}
	fmt.Println(counts(m)["y"])
	v, ok := counts(m)["z"]
	fmt.Println(v, ok)
}
`)
	if strings.Contains(rust, "}).get(") {
		t.Fatalf("the lookup should go through the conversion's map handle:\n%s", rust)
	}
}
