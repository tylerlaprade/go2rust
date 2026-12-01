package main

import (
	"regexp"
	"strings"
	"testing"
)

// TestLocalDefinedScalarTypeIsHoistedNewtype checks that a defined type over
// a basic type declared in a function becomes the newtype a package-level
// one is, written once at the top level, and that a variable of it is copied
// into a map literal instead of moved out of its cell.
func TestLocalDefinedScalarTypeIsHoistedNewtype(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	type Count int
	type Flag bool
	var total Count = 12
	var on Flag = total > 10
	counts := map[string]Count{"a": total}
	fmt.Println(counts["a"], on, !on)
}
`)
	for _, want := range []string{
		"pub struct Count(",
		"pub struct Flag(",
		`("a".to_string(), Rc::new(RefCell::new(Some((*total.borrow().as_ref().unwrap()).clone()))))`,
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
	if strings.Count(rust, "pub struct Count(") != 1 {
		t.Fatalf("the local type is written once:\n%s", rust)
	}
	if !strings.Contains(rust, "\npub struct Count(") {
		t.Fatalf("the local type is hoisted out of main to the top level:\n%s", rust)
	}
}

// TestLocalDefinedTypesHoistOnlyUniqueScalarNames checks that a local
// defined basic type whose name another type of the package has is
// declared in a module of its own, so one top-level name never stands for
// two declarations, and that the interface helpers name no local
// collection type, which is declared inside its function.
func TestLocalDefinedTypesHoistOnlyUniqueScalarNames(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func f() {
	type T int
	type Only int
	var a T = 3
	var o any = Only(1)
	fmt.Println(a, o)
}

func g() {
	type T string
	type L []int
	var s T = "x"
	var l any = L{1}
	fmt.Println(s, l)
}
`)
	if strings.Count(rust, "pub struct T(") != 2 || strings.Count(rust, "pub mod __go_local_type_") != 2 {
		t.Fatalf("each local type whose name the package has twice is declared in a module of its own:\n%s", rust)
	}
	if !strings.Contains(rust, "\npub struct Only(") {
		t.Fatalf("a uniquely named local scalar type is hoisted:\n%s", rust)
	}
	// A uniquely named local slice type is hoisted too, so the helpers
	// can name it (#519).
	if !strings.Contains(rust, "\npub struct L(") || !strings.Contains(rust, "downcast_ref::<L>") {
		t.Fatalf("a uniquely named local collection type is hoisted and printed:\n%s", rust)
	}
}

// TestHoistedLocalScalarTypeUsesItsBasicType checks that a hoisted local type
// spelled with a local alias, which stays in its function, or in
// parentheses is declared with its basic type at the top level.
func TestHoistedLocalScalarTypeUsesItsBasicType(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	type Base = int
	type Count Base
	type Name (string)
	var c Count = 3
	var n Name = "x"
	fmt.Println(c, n)
}
`)
	if strings.Contains(rust, "pub struct Count(pub Base)") || strings.Contains(rust, "Option<Base>") {
		t.Fatalf("the hoisted type must not name the function's alias:\n%s", rust)
	}
	if !strings.Contains(rust, "\npub struct Count(") || !strings.Contains(rust, "\npub struct Name(") {
		t.Fatalf("both local types are hoisted:\n%s", rust)
	}
}

// TestBindingDoesNotShadowHoistedLocalType checks that a binding named as a
// hoisted local type, the tuple struct n, is renamed, as one named as a
// package-level tuple struct is.
func TestBindingDoesNotShadowHoistedLocalType(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func f(n int) int { return n * 2 }

func main() {
	type n int
	var x n = 1
	fmt.Println(x, f(3))
}
`)
	// n may also be renamed n_, as a type named like a helper binding is;
	// either way no binding of f takes the tuple struct's name.
	switch {
	case strings.Contains(rust, "\npub struct n("):
		if strings.Contains(rust, "fn f(n: ") || strings.Contains(rust, "fn f(mut n: ") {
			t.Fatalf("f's parameter must not shadow the tuple struct n:\n%s", rust)
		}
	case strings.Contains(rust, "\npub struct n_("):
		if strings.Contains(rust, "fn f(n_: ") || strings.Contains(rust, "fn f(mut n_: ") {
			t.Fatalf("f's parameter must not shadow the tuple struct n_:\n%s", rust)
		}
	default:
		t.Fatalf("the local type is hoisted:\n%s", rust)
	}
}

// TestHoistedLocalTypeNamedLikeHelperBindingIsRenamed checks that a hoisted
// local type named like a binding of the generated helpers, v, gets the
// collision-safe name a package-level one gets.
func TestHoistedLocalTypeNamedLikeHelperBindingIsRenamed(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	type v int
	var a any = v(1)
	fmt.Println(a)
}
`)
	if strings.Contains(rust, "\npub struct v(") || !strings.Contains(rust, "\npub struct v_(") {
		t.Fatalf("the hoisted v is renamed v_:\n%s", rust)
	}
}

// A type named as a trait the Rust code imports, use std::fmt::{Display,
// Formatter}, takes another name, hoisted from a function or declared in the
// package. An interface's trait takes another name too (#469).
func TestTypeNamedLikeImportedRustTraitIsRenamed(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Formatter struct{ Width int }

type Debug interface{ Dump() string }

func main() {
	type Display int
	var d Display = 2
	fmt.Println(d, Formatter{1})
}
`)
	for _, want := range []string{"\npub struct Display_(", "\npub struct Formatter_ {", "\npub trait Debug_:"} {
		if !strings.Contains(rust, want) {
			t.Errorf("missing %q in:\n%s", want, rust)
		}
	}
	for _, unwanted := range []string{"\npub struct Display(", "\npub struct Formatter {", "\npub trait Debug:"} {
		if strings.Contains(rust, unwanted) {
			t.Errorf("unexpected %q in:\n%s", unwanted, rust)
		}
	}
}

// TestLocalTypeNamedLikePackageValueIsNotHoisted checks that a local scalar
// type sharing its name with a package-level function or variable, in Go or
// in a function's Rust spelling, is not hoisted next to it.
func TestLocalTypeNamedLikePackageValueGetsAModule(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

func measure() int { return 4 }

var _ = measure()

func readValue() int { return 5 }

var total = 3

func main() {
	type measure int
	type read_value int
	type total int
	type unique int
	var a measure = 1
	var b read_value = 2
	var c total = 3
	var d unique = 4
	_, _, _, _ = a, b, c, d
	_ = readValue()
}
`)
	for _, name := range []string{"measure", "read_value", "total"} {
		if strings.Count(rust, "pub struct "+name+"(") != 1 {
			t.Fatalf("%s is declared once:\n%s", name, rust)
		}
	}
	if strings.Count(rust, "pub mod __go_local_type_") != 3 || strings.Count(rust, "use self::__go_local_type_") != 3 {
		t.Fatalf("each type sharing a package-level name is declared in a module that main imports:\n%s", rust)
	}
	if !strings.Contains(rust, "self::read_value()") {
		t.Fatalf("readValue() is the function, not the local read_value type:\n%s", rust)
	}
	if !strings.Contains(rust, "\npub struct unique(") {
		t.Fatalf("a name nothing else has is hoisted:\n%s", rust)
	}
}

// TestHoistedLocalTypeGetsGenericCopyTraits checks that a hoisted local type
// that instantiates a generic struct, Holder[Count], gets the copy traits
// the struct's field clone asks of it.
func TestHoistedLocalTypeGetsGenericCopyTraits(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Holder[T any] struct{ V T }

func main() {
	type Count int
	h := Holder[Count]{V: 3}
	c := h
	c.V = 4
	fmt.Println(h.V, c.V)
}
`)
	if !strings.Contains(rust, "for Count") || !strings.Contains(rust, "GoTypeParamFieldClone for Count") {
		t.Fatalf("Count should get the generic field copy trait:\n%s", rust)
	}
}

// A range over a defined integer bounds the loop by the integer inside the
// newtype, and its key is the newtype.
func TestRangeOverDefinedIntegerKeyIsTheNewtype(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Steps int

func main() {
	var n Steps = 3
	sum := Steps(0)
	for i := range n {
		sum += i
	}
	fmt.Println(sum)
}
`)
	if !strings.Contains(rust, ".map(|__range_value| Steps(Rc::new(RefCell::new(Some(__range_value)))))") {
		t.Fatalf("the key should be a Steps:\n%s", rust)
	}
	if strings.Contains(rust, "__range_len = (*n.borrow().as_ref().unwrap())") {
		t.Fatalf("the bound should be the integer inside n:\n%s", rust)
	}
}

// A taken name moves to the first spelling no type of the package has:
// Duration is Duration__ next to a Duration_ of the program's own. A local
// whose name ends in _local takes another _local, apart from a binding
// renamed for a type.
func TestTakenNamesStayApartFromTheProgramsNames(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Duration int

type Duration_ string

type Count int

func main() {
	var d Duration = 1
	e := Duration_("x")
	Count := 1
	Count_local := 2
	fmt.Println(d, e, Count, Count_local)
}
`)
	for _, want := range []string{"\npub struct Duration__(", "\npub struct Duration_(", "let mut Count_local = ", "let mut Count_local_local = "} {
		if !strings.Contains(rust, want) {
			t.Errorf("missing %q in:\n%s", want, rust)
		}
	}
}

// A * width that is a defined integer is the integer inside its newtype, as
// fmt takes a width of any integer type.
func TestRuntimeFormatWidthUnwrapsDefinedInteger(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Count int

func main() {
	format := "%*d|"
	fmt.Println(fmt.Sprintf(format, Count(4), 7))
}
`)
	if !strings.Contains(rust, "let __named_basic = go_format_named_basic_value(arg);") {
		t.Fatalf("the width should be read out of the newtype:\n%s", rust)
	}
}

// A function's integer type that is not hoisted, named like a package
// function, is a newtype too (#490): a range over it reads the integer
// inside it and makes keys of the newtype.
func TestRangeOverModuleLocalIntegerReadsTheInteger(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

func Steps() {}

func main() {
	type Steps int
	var n Steps
	for i := range n {
		_ = i
	}
}
`)
	if !strings.Contains(rust, "for i in (0..({ let __range_len = (*(*n.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()); __range_len })).map(|__range_value| Steps(") {
		t.Fatalf("the bound should be the integer inside n, and the keys Steps:\n%s", rust)
	}
}

// A binding named like the Rust name a type takes, Display_ for a hoisted
// type Display, is renamed as a binding named like a tuple struct is.
func TestBindingNamedLikeTakenTypeNameIsRenamed(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	type Display int
	Display_ := 1
	var d Display = 2
	fmt.Println(Display_, d)
}
`)
	if !strings.Contains(rust, "\npub struct Display_(") || !strings.Contains(rust, "let mut Display__local = ") {
		t.Fatalf("the binding should not meet the type Display_:\n%s", rust)
	}
}

// A taken name moves past the names of hoisted function types too: Display
// is Display__ next to another function's hoisted Display_.
func TestTakenNameSkipsHoistedLocalTypes(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func a() {
	type Display int
	fmt.Println(Display(1))
}

func b() {
	type Display_ string
	fmt.Println(Display_("x"))
}

func main() {
	a()
	b()
}
`)
	if !strings.Contains(rust, "\npub struct Display__(") || !strings.Contains(rust, "\npub struct Display_(") {
		t.Fatalf("the two hoisted types should have two names:\n%s", rust)
	}
}

func TestTakenNameSkipsPackageValues(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Duration int

var Duration_ int = 7

func main() {
	Duration_ += int(Duration(3))
	fmt.Println(Duration(1), Duration_)
}
`)
	if !strings.Contains(rust, "\npub struct Duration__(") {
		t.Fatalf("the type should move past the variable named Duration_:\n%s", rust)
	}
}

func TestStringRangeSourceNamedLocalUsesItsRename(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func count(s_local string) int {
	n := 0
	for _, r := range s_local {
		if r != ' ' {
			n++
		}
	}
	return n
}

func main() {
	fmt.Println(count("a b"))
}
`)
	if regexp.MustCompile(`\bs_local\b`).MatchString(rust) {
		t.Fatalf("every use of s_local should be its rename, s_local_local:\n%s", rust)
	}
}

func TestLocalConstantNamedLocalUsesItsRename(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	const s_local = "hello"
	fmt.Println(s_local)
}
`)
	if regexp.MustCompile(`\bs_local\b`).MatchString(rust) || !strings.Contains(rust, "s_local_local") {
		t.Fatalf("the constant s_local and its use should both be s_local_local:\n%s", rust)
	}
}

func TestHoistedTypeSkipsLocalCollectionTypeName(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	type Display int
	type Display_ []int
	var d Display = 2
	xs := Display_{1, 2}
	fmt.Println(int(d) + len(xs))
}
`)
	if !strings.Contains(rust, "\npub struct Display__(") {
		t.Fatalf("the hoisted Display should move past the local type Display_:\n%s", rust)
	}
}

func TestHoistedTypeSkipsConstantRustName(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

const foo = 2

func main() {
	type FOO int
	var x FOO = 3
	fmt.Println(x, foo)
}
`)
	if !strings.Contains(rust, "\npub struct FOO_(") {
		t.Fatalf("the hoisted FOO should move past the constant foo, written FOO:\n%s", rust)
	}
}

func TestLocalTypeNamedLikeRuntimeHelperIsRenamed(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func helperNamed() int {
	type GoChannel int
	var g GoChannel = 3
	return int(g)
}

func main() {
	ch := make(chan int, 1)
	ch <- helperNamed()
	fmt.Println(<-ch)
}
`)
	if strings.Contains(rust, "pub struct GoChannel(") || !strings.Contains(rust, "\npub struct GoChannel_(") {
		t.Fatalf("a hoisted local type named like a runtime helper should take another name:\n%s", rust)
	}
}
