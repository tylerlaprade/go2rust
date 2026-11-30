package main

import (
	"strings"
	"testing"
)

// TestAnyMapKeysByValue checks that a map keyed by any is a map of GoAnyKey,
// whose keys are the values the interfaces hold: a plain operand is boxed
// into the key, an interface variable's value is copied into it, nil is the
// key that holds nothing, and a struct the package boxes gets the order a
// key needs (#440).
func TestAnyMapKeysByValue(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type P struct{ X int }

func main() {
	m := map[any]int{"a": 1}
	m[1] = 2
	var k any = P{1}
	m[k]++
	m[nil] = 3
	x := 4
	m[&x] = 5
	delete(m, "a")
	for key := range m {
		fmt.Println(key)
	}
}
`)
	for _, want := range []string{
		"BTreeMap::<GoAnyKey, ",
		"struct GoAnyKey(",
		"fn go_any_key_cmp(",
		"GoAnyKey(None, 0)",
		"Ord)]\npub struct P {",
		".value();",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
	if strings.Contains(rust, "GoLocalPtrKey<Box<dyn Any") || strings.Contains(rust, "GoLocalPtrKey<i64>") {
		t.Fatalf("an any key is not keyed by a cell's address:\n%s", rust)
	}
}

// TestAnyMapKeyOfUnhashableValuePanics checks that a map[any] key Go cannot
// hash panics when the key is made, before the map is looked at: a slice
// operand at once, and a boxed one by its dynamic type.
func TestAnyMapKeyOfUnhashableValuePanics(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

func main() {
	m := map[any]int{}
	m[[]int{1}] = 7
	var k any = map[string]int{}
	_ = m[k]
}
`)
	for _, want := range []string{
		`GoAnyKey::unhashable("runtime error: hash of unhashable type []int")`,
		`panic!("{}", "runtime error: hash of unhashable type map[string]int")`,
		"go_any_key_check(",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
}

// TestAnyMapKeyOrdersFloatArraysAndUnnamedStructs checks that an array of
// floats, which has no Rust Ord, orders element by element in the total
// order its floats have, that one holding a NaN is a key of its own, and
// that an unnamed struct boxed into a key gets the order a key needs.
func TestAnyMapKeyOrdersFloatArraysAndUnnamedStructs(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

func main() {
	m := map[any]int{}
	m[[1]float64{1.5}] = 7
	m[struct{ X int }{1}] = 9
	_ = m[[1]float64{1.5}] + m[struct{ X int }{1}]
}
`)
	for _, want := range []string{
		"impl<'a, T: PartialOrd + std::fmt::Debug> GoAnyCmpByPartialOrd for &GoAnyCmpProbe<'a, T>",
		"(&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe()",
		"PartialOrd, Ord)]\npub struct AnonymousStruct",
		"if let Some(v) = left.downcast_ref::<[f64; 1]>() { let r = right.downcast_ref::<[f64; 1]>().unwrap(); return v.go_key_cmp(r); }",
		"|| __value.downcast_ref::<[f64; 1]>().map_or(false, |__a| __a.go_key_has_nan())",
		"impl<T: GoAnyKeyFloats, const N: usize> GoAnyKeyFloats for [T; N] {",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
}

// TestAnyMapKeyOrdersChannelsByIdentity checks that a channel boxed into a
// map[any] key is ordered by its identity, and that an unhashable operand is
// evaluated before its key panics.
func TestAnyMapKeyOrdersChannelsByIdentity(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

func key() []int { return nil }

func main() {
	c := make(chan int)
	m := map[any]int{}
	m[c] = 7
	_ = m[c]
	_ = m[key()]
}
`)
	for _, want := range []string{
		"return v.go_identity().cmp(&right.downcast_ref::<GoChannel<i64>>().unwrap().go_identity());",
		"fn go_identity(",
		"{ let _ = ",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
}

// A *[]int is the cell a []int's variable is, so the two box as one payload
// type. A key of that type orders as the pointer, which is a key, rather than
// panic as unhashable.
func TestAnyMapKeyOfPointerToSliceIsHashable(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

func main() {
	s := []int{1}
	var boxed any = s
	_ = boxed
	m := map[any]int{}
	m[&s] = 7
	_ = m[&s]
}
`)
	if strings.Contains(rust, `panic!("{}", "runtime error: hash of unhashable type []int")`) {
		t.Fatalf("a pointer to a slice must not be rejected as the slice:\n%s", rust)
	}
	if !strings.Contains(rust, "struct GoAnyKey(") {
		t.Fatalf("missing GoAnyKey:\n%s", rust)
	}
}

// A complex number is a comparable key: it orders by its real part, then its
// imaginary part, one with a NaN part is a key of its own, and the copy a key
// keeps and the text it prints come from complex cases of go_any_try_clone
// and format_any.
func TestAnyMapKeyOfComplexNumber(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	m := map[any]int{}
	m[complex(1, 2)] = 7
	fmt.Println(m)
}
`)
	for _, want := range []string{
		"if let Some(v) = left.downcast_ref::<num::Complex<f64>>() { let r = right.downcast_ref::<num::Complex<f64>>().unwrap(); return v.re.go_key_cmp(&r.re).then_with(|| v.im.go_key_cmp(&r.im)); }",
		"|| __value.downcast_ref::<num::Complex<f64>>().map_or(false, |__c| __c.re.is_nan() || __c.im.is_nan())",
		"if let Some(v) = value.downcast_ref::<num::Complex<f64>>() { return Some(Box::new(*v) as Box<dyn Any>); }",
		"} else if let Some(v) = value.downcast_ref::<num::Complex<f64>>() {\n        go_display_value(v)\n",
	} {
		if !strings.Contains(rust, want) {
			t.Errorf("missing %q in:\n%s", want, rust)
		}
	}
}

// A struct with an interface{} field orders the field by its value's
// dynamic type, then its text, so a program that boxes it into a map[any]
// key builds, and 1 and "1" are apart.
func TestStructWithInterfaceFieldOrdersByText(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

type Object struct {
	Name string
	Decl any
}

func main() {
	m := map[any]int{}
	m[Object{"a", 1}] = 1
	_ = m[Object{"a", 1}]
}
`)
	if !strings.Contains(rust, `let __left = { let __guard = self.decl.borrow(); __guard.as_ref().map(|__value| { let __text = format_any(__value.as_ref()); (std::any::Any::type_id(__value.as_ref()), if __text == "-0" { "0".to_string() } else { __text }) }) };`) {
		t.Fatalf("the interface field should order by its text:\n%s", rust)
	}
	if strings.Contains(rust, "let __left = { self.decl.borrow().as_ref().cloned() };") {
		t.Fatalf("a boxed value has no Clone:\n%s", rust)
	}
}

func TestSharedUnhashableTypesReachAnotherPackagesKeys(t *testing.T) {
	beginProgramAnyCases()
	defer endProgramAnyCases()
	recordProgramAnyUnhashableType("Rc<RefCell<Option<Vec<i64>>>>", "[]int")
	ht := &HelperTracker{needsGoAnyKey: true}
	got := currentProgramAnyCases.unhashableTypesFor(ht)
	if got["Rc<RefCell<Option<Vec<i64>>>>"] != "[]int" {
		t.Fatalf("a package's map[any] key should panic for a slice another package boxed: %v", got)
	}
	if ht.anyUnhashableTypes != nil {
		t.Fatalf("the package's own set should be left as it was: %v", ht.anyUnhashableTypes)
	}
}
