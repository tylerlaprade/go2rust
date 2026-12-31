package plain

import (
	"strings"
	"testing"
)

func TestOneLetForEachVariable(t *testing.T) {
	for code, want := range map[string]string{
		"a,b:=1,2;print(a,b)":            "let a: isize = 1; let b: isize = 2;",
		"var a,b int;print(a,b)":         "let a: isize = 0; let b: isize = 0;",
		"a,b:=1,2;{a,b:=b,a;print(a,b)}": "let (a, b): (isize, isize) = (b, a);",
	} {
		if text := oneLine(t, "package main\nfunc main(){"+code+"}"); !strings.Contains(text, want) {
			t.Errorf("missing %s: %s", want, text)
		}
	}
}
