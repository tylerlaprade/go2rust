package main

import (
	"strings"
	"testing"
)

// A literal of an alias of an unnamed map or array type is the collection
// itself, the alias's Rust type being the collection's handle, and a
// return of one is not wrapped again (#389).
func TestAliasCollectionLiteralsAreTheirCollections(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type counts = map[string]int

type pair = [2]string

type ints = []int

func f() counts { return counts{"f": 9} }

func g() ints { return ints{1} }

func main() {
	m := counts{"n": 1}
	p := pair{"a", "b"}
	fmt.Println(m, p, f(), g(), len(ints{}))
}
`)
	for _, want := range []string{
		`let mut m = Rc::new(RefCell::new(Some(BTreeMap::<String, Rc<RefCell<Option<i64>>>>::from([("n".to_string(), Rc::new(RefCell::new(Some(1i64))))]))));`,
		"Vec::<i64>::new()",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("expected %q:\n%s", want, rust)
		}
	}
	if strings.Contains(rust, "counts {") || strings.Contains(rust, "pair {") {
		t.Fatalf("an alias collection literal should not be a struct literal:\n%s", rust)
	}
	if strings.Contains(rust, "Rc::new(RefCell::new(Some(Rc::new(RefCell::new(Some(") {
		t.Fatalf("a returned alias collection literal should be wrapped once:\n%s", rust)
	}
}
