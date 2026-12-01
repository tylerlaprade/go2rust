package main

import (
	"strings"
	"testing"
)

// gc runs idx, then drop, and only then looks m up in m[idx()] + drop()
// (#544). The left operand's call goes into a binding first, the right
// operand into a temporary, and the lookup reads the binding after both.
func TestBinaryLeftOperandIndexesAfterTheRightOperandsCall(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

var m = map[int]int{0: 1}

func idx() int { return 0 }

func drop() int { delete(m, 0); return 5 }

func main() {
	x := m[idx()] + drop()
	_ = x
}
`)
	call := strings.Index(rust, "let __go_lhs_call_")
	right := strings.Index(rust, "let __go_rhs_")
	value := strings.Index(rust, "let __go_binary_value")
	if call < 0 || right < 0 || value < 0 || !(call < right && right < value) {
		t.Fatalf("idx() should be bound, then drop(), then m read:\n%s", rust)
	}
	if strings.Contains(rust, "let __go_lhs_1") {
		t.Fatalf("the left operand should not be evaluated whole before drop():\n%s", rust)
	}
	name := rust[call+len("let ") : call+len("let ")+strings.Index(rust[call+len("let "):], " ")]
	if !strings.Contains(rust[value:], name) {
		t.Fatalf("the lookup should read %s:\n%s", name, rust)
	}
}

// A left operand that is one call reads nothing beside it, so its call
// is not bound apart from it.
func TestBinaryLeftOperandThatIsOneCallKeepsItsForm(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

var s = []int{1}

func read(v int) int { return v }

func set() int { s[0] = 9; return 0 }

func main() {
	x := read(s[0]) + set()
	_ = x
}
`)
	if strings.Contains(rust, "__go_lhs_call_") {
		t.Fatalf("read(s[0]) should not have its call bound apart:\n%s", rust)
	}
}

// == of values that are not basic binds the calls of both operands, in
// order, before it reads the operands' storage.
func TestBinaryComparisonOfInterfacesReadsAfterBothCalls(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

var vals = map[string]any{"k": 1}

func key() string { return "k" }

func swap() any { vals["k"] = 2; return 2 }

func main() {
	same := vals[key()] == swap()
	differs := vals["k"] != swap()
	_, _ = same, differs
}
`)
	if strings.Count(rust, "let __go_cmp_call_") != 3 {
		t.Fatalf("key(), swap() and swap() should each be bound:\n%s", rust)
	}
	key := strings.Index(rust, "key()")
	swap := strings.Index(rust, "swap()")
	value := strings.Index(rust, "let __go_binary_value")
	if key < 0 || swap < 0 || value < 0 || !(key < swap && swap < value) {
		t.Fatalf("key() and swap() should run before vals is read:\n%s", rust)
	}
}

// A comparison whose left operand reads nothing a call can change keeps its
// usual form.
func TestBinaryComparisonOfCallsKeepsItsForm(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

func a() any { return 1 }

func b() any { return 1 }

func main() {
	local := any(1)
	same := a() == b()
	again := local == b()
	_, _ = same, again
}
`)
	if strings.Contains(rust, "__go_cmp_call_") {
		t.Fatalf("a() == b() and local == b() should keep their form:\n%s", rust)
	}
}
