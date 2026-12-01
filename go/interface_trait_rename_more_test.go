package main

import (
	"strings"
	"testing"
)

// TestRenamedTraitInQualifiedHelperCalls checks that the qualified
// __go_as_any call of an interface embedding two others names the renamed
// trait, and that a function's own interface named Formatter is renamed
// where it is used as where it is declared.
func TestRenamedTraitInQualifiedHelperCalls(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Display interface{ Show() string }

type Viewer interface{ View() string }

type Both interface {
	Display
	Viewer
}

type item struct{}

func (item) Show() string { return "show" }
func (item) View() string { return "view" }

func main() {
	var b Both = item{}
	var c Both = item{}
	fmt.Println(b == c)
	type Formatter interface{ Format() string }
	var f Formatter = fmtItem{}
	fmt.Println(f.Format())
}

type fmtItem struct{}

func (fmtItem) Format() string { return "formatted" }
`)
	if strings.Contains(rust, " Display::__go_as_any(") || strings.Contains(rust, "(Display::__go_as_any(") {
		t.Fatalf("the qualified call must name Display_, not std's Display:\n%s", rust)
	}
	if !strings.Contains(rust, "Box<dyn Formatter_>") || strings.Contains(rust, "Box<dyn Formatter>") {
		t.Fatalf("the function's Formatter is the trait Formatter_ everywhere:\n%s", rust)
	}
}
