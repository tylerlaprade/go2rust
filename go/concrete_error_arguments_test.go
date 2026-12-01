package main

import (
	"path/filepath"
	"strings"
	"testing"
)

// A value of a type that implements error, made by a conversion or a call,
// is boxed as an error where a method or a function value takes an error,
// not passed as the cell of its own type (#525,
// concrete_errors_for_error_parameters).
func TestConcreteErrorCallResultsAreBoxedAsErrors(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type E string

func (e E) Error() string { return "E:" + string(e) }

type P struct{ msg string }

func (p *P) Error() string { return "P:" + p.msg }

func newP(msg string) *P { return &P{msg} }

type Logger struct{}

func (Logger) Log(err error) string { return err.Error() }

func main() {
	var l Logger
	f := func(err error) string { return err.Error() }
	fmt.Println(l.Log(E("m")), f(E("c")), l.Log(newP("n")), f(newP("d")))
}
`)
	if strings.Contains(rust, "log(newP(") || strings.Contains(rust, "f(new_p(") || strings.Contains(rust, "(new_p(Rc::new(RefCell::new(Some(\"n\"") {
		t.Fatalf("the *P a call returns goes in boxed as an error:\n%s", rust)
	}
	if strings.Count(rust, ") as Rc<dyn StdError>") < 4 {
		t.Fatalf("each of the four values is boxed as an error:\n%s", rust)
	}
}

// Another package's error parameter boxes the value too.
func TestConcreteErrorArgumentsToAnotherPackageAreBoxed(t *testing.T) {
	tempDir := t.TempDir()
	writeTestFile(t, filepath.Join(tempDir, "go.mod"), "module example.com/errarg\n\ngo 1.22\n")
	writeTestFile(t, filepath.Join(tempDir, "dep", "dep.go"), "package dep\n\nfunc Show(err error) string { return err.Error() }\n")
	writeTestFile(t, filepath.Join(tempDir, "main.go"), `package main

import (
	"fmt"

	"example.com/errarg/dep"
)

type E string

func (e E) Error() string { return "E:" + string(e) }

type P struct{ msg string }

func (p *P) Error() string { return "P:" + p.msg }

func main() {
	var err error = E("v")
	fmt.Println(dep.Show(E("x")), dep.Show(&P{"y"}), dep.Show(err))
}
`)
	generator := NewProjectGenerator([]string{filepath.Join(tempDir, "main.go")})
	if err := generator.Generate(); err != nil {
		t.Fatalf("Generate() error = %v", err)
	}
	mainRS := mustReadFile(t, filepath.Join(tempDir, "main.rs"))
	if strings.Contains(mainRS, "show(Rc::new(RefCell::new(Some(E(") || strings.Contains(mainRS, "show(Rc::new(RefCell::new(Some(Rc::new(RefCell::new(Some(P {") {
		t.Fatalf("an E or a *P goes to dep.Show as an error, not as its own cell:\n%s", mainRS)
	}
	if strings.Count(mainRS, ") as Rc<dyn StdError>") < 2 {
		t.Fatalf("E and *P are boxed as errors:\n%s", mainRS)
	}
}
