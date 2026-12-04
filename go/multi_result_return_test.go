package main

import (
	"regexp"
	"strings"
	"testing"
)

// return f() where one of f's results goes into an interface result of
// another type binds f's results first and returns them as variables, so
// each is converted into its result: the map is boxed as an any (#626).
func TestReturnOfCallConvertsResultsIntoInterfaces(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func anyPair() (any, error) { return pair() }

func pair() (map[string]int, error) { return map[string]int{"a": 1}, nil }

func same() (map[string]int, error) { return pair() }

func main() {
	a, err := anyPair()
	fmt.Println(a, err)
	m, _ := same()
	fmt.Println(m)
}
`)
	// The temporaries are numbered across the files a run translates.
	bind := regexp.MustCompile(`let \(mut (__go_mv_\d+)_0, mut __go_mv_\d+_1\) = pair\(\);`).FindStringSubmatch(rust)
	if bind == nil {
		t.Fatalf("pair()'s results should be bound first:\n%s", rust)
	}
	if want := "Box::new(" + bind[1] + "_0.clone()) as Box<dyn Any>"; !strings.Contains(rust, want) {
		t.Fatalf("missing %q:\n%s", want, rust)
	}
	// Results of the same types are returned as the callee's tuple.
	same := rust[strings.Index(rust, "fn same("):]
	same = same[:strings.Index(same, "\n}")]
	if strings.Contains(same, "__go_mv_") {
		t.Fatalf("return pair() into the same types should not bind the results:\n%s", same)
	}
}
