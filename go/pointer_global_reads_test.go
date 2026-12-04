package main

import (
	"path/filepath"
	"strings"
	"testing"
)

// A package-level pointer variable's cell holds the pointer, read in a
// statement of its own so its lock ends there: []*T{G, f()} where f reads
// G too doesn't lock the cell twice (docs/core_model.md).
func TestPackageGlobalPointerIsReadInAStatementOfItsOwn(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type T struct{ n int }

var G = &T{1}

func f() *T { return G }

func main() {
	list := []*T{G, f()}
	fmt.Println(len(list))
}
`)
	if !strings.Contains(rust, "{ let __global_ptr = (*G.borrow().as_ref().unwrap()).clone(); __global_ptr }") {
		t.Fatalf("G should be read in a statement of its own:\n%s", rust)
	}
}

// Another package's pointer global, time.UTC, is its pointer in a struct
// field and as a map value, as a package-level pointer is.
func TestSourceMappedPointerGlobalInFieldsAndMapValues(t *testing.T) {
	dir := generateSourceIoProject(t, "example.com/pointer-global-fields", `package main

import (
	"fmt"
	"time"
)

type Cal struct{ loc *time.Location }

func main() {
	c := Cal{loc: time.UTC}
	m := map[string]*time.Location{"utc": time.UTC}
	fmt.Println(c.loc, m["utc"])
}
`)
	mainRS := mustReadFile(t, filepath.Join(dir, "main.rs"))
	for _, want := range []string{
		"Cal { loc: { let __global_ptr = (*time::UTC.",
		"(\"utc\".to_string(), { let __global_ptr = (*time::UTC.",
	} {
		if !strings.Contains(mainRS, want) {
			t.Fatalf("missing %q:\n%s", want, mainRS)
		}
	}
}
