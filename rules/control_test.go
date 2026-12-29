package rules

import (
	"strings"
	"testing"
)

func TestRangeCallWithoutCaptures(t *testing.T) {
	rust := emitTypes(t, `package p
func run(seq func(func(int) bool)) {
	for n := range seq { println(n) }
}
`)
	if strings.Contains(rust, "{ \n") || !strings.Contains(rust, "gort::Func::get(&seq)(gort::Func::from(") {
		t.Errorf("unexpected range call:\n%s", rust)
	}
}

func TestContinueTakesTheLoopsStep(t *testing.T) {
	loop := func(init, post, body string) string {
		return emitTypes(t, "package p\nfunc use(func()) {}\nfunc f(xs []int) {\n\tk := 1\n\tfor "+init+"; k < 9; "+post+" {\n"+body+"\n\t}\n}\n")
	}
	for _, c := range []struct{ name, init, post, body, want string }{
		{"increment", "i := 0", "i++", "if i == 2 { continue }", "i += 1; continue;"},
		{"decrement", "i := 9", "i--", "if i == 2 { continue }", "i -= 1; continue;"},
		{"constant", "i := 0", "i += 2", "if i == 2 { continue }", "i += 2; continue;"},
		{"outside", "", "k++", "if k == 2 { continue }", "k += 1; continue;"},
		{"from an inner loop", "i := 0", "i++", "for range xs { continue }\nfor { if i == 2 { break }; for { break }; continue }", "continue;"},
	} {
		rust := loop(c.init, c.post, c.body)
		if !strings.Contains(strings.Join(strings.Fields(rust), " "), c.want) || strings.Contains(rust, "'body") {
			t.Errorf("%s: want %q and no labeled body in:\n%s", c.name, c.want, rust)
		}
	}
	for _, c := range []struct{ name, init, post, body string }{
		{"hidden by the body", "i := 0", "i++", "i := i * 2; if i == 2 { continue }"},
		{"hidden by an if", "i := 0", "i++", "if i := i + 1; i == 2 { continue }"},
		{"hidden once", "i := 0", "i++", "if i == 1 { continue }; if i := i + 1; i == 2 { continue }"},
		{"captured", "i := 0", "i++", "if i == 2 { continue }; use(func() { i++ })"},
		{"a variable step", "i := 0", "i += k", "if i == 2 { continue }"},
		{"two steps", "i, j := 0, 0", "i, j = i+1, j+1", "if i == 2 { continue }; _ = j"},
		{"an element", "", "xs[0]++", "if k == 2 { continue }"},
	} {
		rust := loop(c.init, c.post, c.body)
		if !strings.Contains(rust, "break 'body_") {
			t.Errorf("%s: want a jump to the step in:\n%s", c.name, rust)
		}
	}
}
