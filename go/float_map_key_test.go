package main

import (
	"strings"
	"testing"
)

// A map keyed by a float is keyed by GoFloatKey: new for keys that go in,
// lookup for keys that only look, and the float itself for a range key.
func TestFloatMapKeys(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	m := map[float64]int{1.5: 1}
	m[2] = 2
	_, ok := m[3]
	delete(m, 1.5)
	for k := range m {
		fmt.Println(k + 1)
	}
	fmt.Println(m, ok)
}
`)
	for _, want := range []string{
		"BTreeMap::<GoFloatKey<f64>, Rc<RefCell<Option<i64>>>>::from([(GoFloatKey::<f64>::new(1.5),",
		"GoFloatKey::<f64>::new(1.5)",
		"GoFloatKey::<f64>::new(2.0)",
		"&GoFloatKey::<f64>::lookup(3.0)",
		"&GoFloatKey::<f64>::lookup(1.5)",
		"struct GoFloatKey<T>(pub T, pub u64);",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("expected %q in:\n%s", want, rust)
		}
	}
}
