package main

import (
	"path/filepath"
	"strings"
	"testing"
)

// TestErrorsIsComparesValueErrorsByValue checks that errors.Is and == on
// errors compare two errors of a comparable error type whose value is the
// error by value, as Go does (#510).
func TestErrorsIsComparesValueErrorsByValue(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import (
	"errors"
	"fmt"
)

type Code int

func (c Code) Error() string { return "code" }

type Detail struct{ N int }

type Pair struct{ D Detail }

func (p Pair) Error() string { return "pair" }

func main() {
	var a error = Code(1)
	var b error = Pair{Detail{1}}
	fmt.Println(errors.Is(a, Code(1)), a == b, b == Pair{Detail{1}})
}
`)
	for _, want := range []string{
		"fn go_error_value_eq(",
		"if let (Some(__a), Some(__b)) = (e.downcast_ref::<Code>(), target.downcast_ref::<Code>()) { return __a == __b; }",
		"if let (Some(__a), Some(__b)) = (e.downcast_ref::<Pair>(), target.downcast_ref::<Pair>()) { return __a == __b; }",
		"std::ptr::addr_eq(&**e, &*target) || go_error_value_eq(e, &target)",
		"std::ptr::addr_eq(&**__l, &**__r) || go_error_value_eq(__l, __r)",
		"#[derive(Debug, Clone, PartialEq)]\npub struct Pair {",
		"#[derive(Debug, Clone, PartialEq)]\npub struct Detail {",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
}

// TestPointerErrorsAreComparedByIdentity checks that an error type the
// program boxes through a pointer, and a pointer-receiver error type, get no
// value comparison: two pointers to equal values are two errors (#510).
func TestPointerErrorsAreComparedByIdentity(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import (
	"errors"
	"fmt"
)

type Pair struct{ A int }

func (p Pair) Error() string { return "pair" }

type PtrErr struct{ msg string }

func (p *PtrErr) Error() string { return p.msg }

func main() {
	var a, b error = &Pair{1}, &Pair{1}
	p := &PtrErr{"x"}
	var c, d error = p, &PtrErr{"x"}
	fmt.Println(a == b, errors.Is(a, b), c == d, errors.Is(c, d))
}
`)
	for _, unwanted := range []string{"downcast_ref::<Pair>()) { return __a == __b; }", "downcast_ref::<PtrErr>()) { return __a == __b; }"} {
		if strings.Contains(rust, unwanted) {
			t.Fatalf("a pointer error is compared by identity only, found %q:\n%s", unwanted, rust)
		}
	}
	// Two boxes of one *PtrErr share the PtrErr's field cells (#527).
	if want := "downcast_ref::<PtrErr>()) { return Rc::ptr_eq(&__a.msg, &__b.msg); }"; !strings.Contains(rust, want) {
		t.Fatalf("a *PtrErr error should compare by its field's cell, missing %q:\n%s", want, rust)
	}
}

// An error struct holding a struct of another package is compared as the
// same error only: markComparableStructWithFields gives neither struct
// equality, so a by-value arm would not build.
func TestErrorHoldingAnotherPackagesStructIsComparedByIdentity(t *testing.T) {
	tempDir := t.TempDir()
	writeTestFile(t, filepath.Join(tempDir, "go.mod"), "module example.com/foreignerr\n\ngo 1.22\n")
	writeTestFile(t, filepath.Join(tempDir, "dep", "dep.go"), "package dep\n\ntype Detail struct{ N int }\n")
	writeTestFile(t, filepath.Join(tempDir, "main.go"), `package main

import (
	"errors"
	"fmt"

	"example.com/foreignerr/dep"
)

type Failure struct{ D dep.Detail }

func (f Failure) Error() string { return "failure" }

type Local struct{ N int }

type Wrapped struct{ L [2]Local }

func (w Wrapped) Error() string { return "wrapped" }

func main() {
	var a error = Failure{dep.Detail{1}}
	var w error = Wrapped{}
	fmt.Println(errors.Is(a, a), errors.Is(w, w))
}
`)
	generator := NewProjectGenerator([]string{filepath.Join(tempDir, "main.go")})
	if err := generator.Generate(); err != nil {
		t.Fatalf("Generate() error = %v", err)
	}
	mainRS := mustReadFile(t, filepath.Join(tempDir, "main.rs"))
	if strings.Contains(mainRS, "e.downcast_ref::<Failure>(), target.downcast_ref::<Failure>()") {
		t.Fatalf("Failure holds dep.Detail, which has no equality here:\n%s", mainRS)
	}
	if !strings.Contains(mainRS, "e.downcast_ref::<Wrapped>(), target.downcast_ref::<Wrapped>()") {
		t.Fatalf("Wrapped holds only its own package's structs and is compared by value:\n%s", mainRS)
	}
}

// An error struct holding a pointer in an array is compared as the same
// error only: the array's derived equality would compare the pointees, and
// two errors pointing to two equal ints are not one error.
func TestErrorHoldingPointersInAnArrayIsComparedByIdentity(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import (
	"errors"
	"fmt"
)

type Failure struct{ P [1]*int }

func (f Failure) Error() string { return "failure" }

type Direct struct{ P *int }

func (d Direct) Error() string { return "direct" }

func main() {
	a, b := 1, 1
	var x, y error = Failure{[1]*int{&a}}, Failure{[1]*int{&b}}
	var u, v error = Direct{&a}, Direct{&b}
	fmt.Println(errors.Is(x, y), x == y, errors.Is(u, v), u == v)
}
`)
	if strings.Contains(rust, "e.downcast_ref::<Failure>(), target.downcast_ref::<Failure>()") {
		t.Fatalf("Failure holds pointers in an array and is compared as the same error only:\n%s", rust)
	}
	if !strings.Contains(rust, "e.downcast_ref::<Direct>(), target.downcast_ref::<Direct>()") {
		t.Fatalf("Direct compares its pointer field by address and is compared by value:\n%s", rust)
	}
}

// An error that is or holds a value with no generated equality, an
// anonymous struct or a named array of structs, is compared as the same
// error only: a by-value arm would not build.
func TestErrorHoldingValuesWithoutEqualityIsComparedByIdentity(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import (
	"errors"
	"fmt"
)

type Anon struct{ D struct{ N int } }

func (a Anon) Error() string { return "anon" }

type Detail struct{ N int }

type Rows [1]Detail

func (r Rows) Error() string { return "rows" }

type Codes [2]int

func (c Codes) Error() string { return "codes" }

type Signal chan int

func (s Signal) Error() string { return "signal" }

type Holder struct{ S Signal }

func (h Holder) Error() string { return "holder" }

func main() {
	var a, b, c error = Anon{}, Rows{}, Codes{1, 2}
	var d, e error = Signal(nil), Holder{}
	fmt.Println(errors.Is(a, a), errors.Is(b, b), errors.Is(c, c), errors.Is(d, d), errors.Is(e, e))
}
`)
	for _, excluded := range []string{"Anon", "Rows", "Signal", "Holder"} {
		if strings.Contains(rust, "e.downcast_ref::<"+excluded+">(), target.downcast_ref::<"+excluded+">()") {
			t.Fatalf("%s holds a value with no equality and is compared as the same error only:\n%s", excluded, rust)
		}
	}
	if !strings.Contains(rust, "e.downcast_ref::<Codes>(), target.downcast_ref::<Codes>()") {
		t.Fatalf("Codes is an array of ints and is compared by value:\n%s", rust)
	}
}

// A type with no equality of its own, type Code complex128 or a struct
// holding one, and a type that gets no StdError impl because its Error is
// promoted from an embedded struct, are compared as the same error only:
// an arm for them would not build.
func TestErrorWithoutEqualityOrItsOwnErrorIsComparedByIdentity(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import (
	"errors"
	"fmt"
	"unsafe"
)

type Code complex128

func (c Code) Error() string { return "code" }

type Gain complex64

type Amp struct{ G Gain }

func (a Amp) Error() string { return "amp" }

type Leaf struct{ N int }

func (l Leaf) Error() string { return "leaf" }

type Outer struct{ Leaf }

type Address unsafe.Pointer

type Failure struct{ P Address }

func (f Failure) Error() string { return "failure" }

func main() {
	var e error = Code(1)
	fmt.Println(errors.Is(e, e), errors.Is(Leaf{1}, Leaf{1}))
}
`)
	for _, excluded := range []string{"Code", "Amp", "Outer", "Failure"} {
		if strings.Contains(rust, "e.downcast_ref::<"+excluded+">(), target.downcast_ref::<"+excluded+">()") {
			t.Fatalf("%s is compared as the same error only:\n%s", excluded, rust)
		}
	}
	if !strings.Contains(rust, "e.downcast_ref::<Leaf>(), target.downcast_ref::<Leaf>()") {
		t.Fatalf("Leaf declares its Error and is compared by value:\n%s", rust)
	}
}

// A type defined from an alias of a basic type stores that basic type, as
// one defined from the basic type does, and gets its equality, so an error
// of it is compared by value.
func TestTypeDefinedFromAnAliasOfABasicTypeHasItsEquality(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import (
	"errors"
	"fmt"
)

type Integer = int

type Code Integer

func (c Code) Error() string { return "code" }

func main() {
	fmt.Println(errors.Is(nil, nil), Code(1) == Code(1))
}
`)
	for _, want := range []string{
		"impl PartialEq for Code {",
		"e.downcast_ref::<Code>(), target.downcast_ref::<Code>()",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
}

// A type whose name spells the helper's ERR placeholder keeps its name in
// go_error_value_eq's arms.
func TestErrorValueEqualityKeepsTypeNamesThatSpellThePlaceholder(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import (
	"errors"
	"fmt"
)

type ERRCode int

func (c ERRCode) Error() string { return "code" }

func main() {
	fmt.Println(errors.Is(ERRCode(1), ERRCode(1)))
}
`)
	if !strings.Contains(rust, "e.downcast_ref::<ERRCode>(), target.downcast_ref::<ERRCode>()") {
		t.Fatalf("ERRCode keeps its name in the arm:\n%s", rust)
	}
}
