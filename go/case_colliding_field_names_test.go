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

// Fields main and Main collide, but func main keeps its name: it is
// Rust's entry point (#387).
func TestCaseCollidingFieldNamesKeepMain(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

type pair struct {
	main int
	Main int
}

func main() {
	_ = pair{1, 2}
}
`)
	if !strings.Contains(rust, "fn main()") || strings.Contains(rust, "main__lower") {
		t.Fatalf("func main should stay main:\n%s", rust)
	}
}

// An import alias that is also a field colliding by case keeps its module
// name: only the field takes the suffix.
func TestCaseCollidingFieldNamesKeepImportModule(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import (
	"fmt"
	runner "os/exec"
)

type pair struct{ runner, Runner int }

func main() {
	p := pair{1, 2}
	_, err := runner.LookPath("x")
	fmt.Println(p.runner, err != nil)
}
`)
	if strings.Contains(rust, "mod runner__lower") || !strings.Contains(rust, "runner::look_path(") {
		t.Fatalf("the import should stay the module runner:\n%s", rust)
	}
	if !strings.Contains(rust, "runner__lower") {
		t.Fatalf("the field runner should take the suffix:\n%s", rust)
	}
}
