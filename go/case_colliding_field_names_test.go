package main

import (
	"strings"
	"testing"
)

// n beside N in one struct are two Rust fields: the unexported one takes a
// suffix wherever it is written, and the exported one keeps its name, as
// another package may write it (#387).
func TestCaseCollidingFieldNamesStayApart(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type pair struct {
	n string
	N string
}

func main() {
	p := pair{n: "a", N: "b"}
	p.n = p.N
	fmt.Println(p)
}
`)
	for _, want := range []string{"pub n__lower: ", "pub n: ", "n__lower: Rc::new(", "(*self.n__lower.borrow()"} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
}
