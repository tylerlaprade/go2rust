package plain

import (
	"strings"
	"testing"
)

const missing = `type missing string
func (m missing) Error() string { return string(m) }
`

func TestErrorMadeFromText(t *testing.T) {
	p := checked(t, `package main
import "fmt"
`+missing+`
const errGone = missing("gone")
func find(n int) error { if n > 0 { return errGone }; return nil }
func main() { err := find(1); if err != nil { fmt.Println(err) }; fmt.Println(err == errGone) }`)
	out := Emit(p)
	if len(out.Refusals) != 0 {
		t.Fatal(out.Refusals)
	}
	rust := rendered(out)
	for _, want := range []string{
		"#[derive(Clone, Copy, PartialEq)]\nstruct Missing(&'static str);",
		`const ERR_GONE: Missing = Missing("gone");`,
		"-> Option<Missing>",
		"Some(ERR_GONE)",
		"if let Some(err) = err {",
		"err == Some(ERR_GONE)",
		`println!("{}", err.error())`,
	} {
		if !strings.Contains(rust, want) {
			t.Errorf("missing %s in %s", want, rust)
		}
	}
	if strings.Contains(rust, "Failure") {
		t.Errorf("one error type needs no shared one: %s", rust)
	}
}

func TestTextTypeRefusals(t *testing.T) {
	for _, tc := range []struct{ body, why string }{
		{`var a error = missing("x"); b := errors.New("y"); fmt.Println(a, b)`, "a user-defined value is stored as an error"},
		{`var a error = missing("x"); fmt.Println(errors.Is(a, a))`, "errors.Is may call a method of the program's own error"},
		{`a := missing("x"); fmt.Println(len(a))`, "a text type with methods is used as plain text"},
		{`a := missing("x"); for range a {}; fmt.Println()`, "a text type with methods is used as plain text"},
		{`var a error; n := 0; n, a = both(); fmt.Println(n, a)`, "a call's result becomes an error on the way out"},
		{`a := missing("x"); a += "y"; fmt.Println()`, "a text type with methods is used as plain text"},
	} {
		imports := `import "fmt"`
		if strings.Contains(tc.body, "errors.") {
			imports += "\nimport \"errors\""
		}
		p := checked(t, "package main\n"+imports+"\n"+missing+"func (m missing) Is(target error) bool { return m == target }\nfunc both() (int, missing) { return 1, \"x\" }\nfunc main() { "+tc.body+" }")
		if got := strings.Join(Check(p), "\n"); !strings.Contains(got, tc.why) {
			t.Errorf("%s: %q", tc.body, got)
		}
	}
	p := checked(t, "package main\nimport \"fmt\"\ntype broken string\nfunc (b broken) Error() string { return string(b)[1:] }\nfunc main() { var e error = broken(\"\"); fmt.Println(e) }")
	if len(Check(p)) == 0 {
		t.Error("fmt catches a panic in Error, so it can't be a plain call")
	}
}
