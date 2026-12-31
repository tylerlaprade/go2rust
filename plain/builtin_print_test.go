package plain

import (
	"strings"
	"testing"
)

func oneLine(t *testing.T, source string) string {
	t.Helper()
	out := Emit(checked(t, source))
	if len(out.Refusals) > 0 {
		t.Fatal(out.Refusals)
	}
	return strings.Join(strings.Fields(rendered(out)), " ")
}

func TestBuiltinPrint(t *testing.T) {
	for code, want := range map[string]string{
		`print("a",n,n>1)`:      `eprint!("a{n}{}", n > 1);`,
		`println("a",n)`:        `eprintln!("a {n}");`,
		`println()`:             `eprintln!();`,
		`print(string(b))`:      `eprint!("{}", char::from(b));`,
		`s:=string(b);print(s)`: `let s = char::from(b).to_string();`,
	} {
		text := oneLine(t, "package main\nfunc main(){n,b:=2,byte(233);_,_=n,b;"+code+"}")
		if !strings.Contains(text, want) {
			t.Errorf("missing %s: %s", want, text)
		}
	}
	for _, code := range []string{"print(1.5)", "print(string(rune(n)))"} {
		if len(Check(checked(t, "package main\nfunc main(){n:=2;_=n;"+code+"}"))) == 0 {
			t.Errorf("accepted %s", code)
		}
	}
}
