package rules

import (
	"regexp"
	"strings"
	"testing"
)

const sameRustFailure = `
The same Go construct has the same Rust, whatever its operands are: a
reader who knows one line knows the others. A rule that writes some
operands another way does it for speed or to follow Go's compiler, and
neither belongs in the translator (AGENTS.md, Operating Rules). Make the
runtime faster instead.
`

func TestSameGoSameRust(t *testing.T) {
	number := map[string]string{"n": "n", "height": "height", "6": "6isize", "8": "8isize", "a.b": "a.b", "s.n": "get!(s.n)", "call()": "call()"}
	list := map[string]string{"more": "more", "a.list": "a.list", "s.other": "get!(s.other)", "lists()": "lists()"}
	for _, construct := range []struct {
		statement string
		operands  map[string]string
	}{
		{"x = x % OPERAND", number},
		{"x = x / OPERAND", number},
		{"x %= OPERAND", number},
		{"x /= OPERAND", number},
		{"x = x*OPERAND + x", number},
		{"s.n = x % OPERAND", number},
		{"s.f = append(s.f, OPERAND)", number},
		{"s.f = append(s.f, x, OPERAND)", number},
		{"s.f = append(s.f, OPERAND...)", list},
		{"l = append(l, OPERAND)", number},
		{"l = append(l, OPERAND...)", list},
		{"*p = append(*p, OPERAND)", number},
		{"m[x] = append(m[x], OPERAND)", number},
		{"s.n = OPERAND", number},
		{"s.f[x] = OPERAND", number},
	} {
		forms := map[string][]string{}
		for operand, rust := range construct.operands {
			body := bodyOf(t, strings.ReplaceAll(construct.statement, "OPERAND", operand))
			form := regexp.MustCompile(`(^|[^\w.])`+regexp.QuoteMeta(rust)+`($|\W)`).ReplaceAllString(body, "${1}OPERAND${2}")
			forms[form] = append(forms[form], operand)
		}
		if len(forms) > 1 {
			t.Errorf("%s has %d forms:", construct.statement, len(forms))
			for form, operands := range forms {
				t.Errorf("  with %s: %s", strings.Join(operands, ", "), form)
			}
		}
	}
	if t.Failed() {
		t.Error(sameRustFailure)
	}
}

func bodyOf(t *testing.T, statement string) string {
	t.Helper()
	rust := emitTypes(t, `package p
const height = 6
type inner struct { b int; list []int }
type box struct { f, other []int; n int }
func call() int { return 1 }
func lists() []int { return nil }
func f(s *box, a inner, x, n int, l, more []int, p *[]int, m map[int][]int) {
	`+statement+`
}
`)
	_, body, found := strings.Cut(rust, "pub fn f(")
	if !found {
		t.Fatalf("no function f in:\n%s", rust)
	}
	_, body, _ = strings.Cut(body, "{\n")
	body, _, _ = strings.Cut(body, "\n}\n")
	return strings.Join(strings.Fields(body), " ")
}
