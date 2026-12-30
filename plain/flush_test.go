package plain

import (
	"strings"
	"testing"
)

func TestFlushBoundary(t *testing.T) {
	for _, tc := range []struct {
		body   string
		needed bool
	}{
		{"fmt.Print(s);fmt.Println()", false},
		{"fmt.Print(s);fmt.Printf(\"!\\n\")", false},
		{"fmt.Print(s);fmt.Println(a[2])", true},
		{"fmt.Print(s);fmt.Scanln(&s);fmt.Println()", true},
		{"fmt.Print(s);for s!=\"\"{};fmt.Println()", true},
		{"fmt.Print(s);if s!=\"\"{return};fmt.Println()", true},
		{"for i,x:=range a{fmt.Print(x);if i!=len(a)-1{fmt.Print(\",\")}};fmt.Println()", false},
		{"for i,x:=range a{if i>0{fmt.Scanln(&s)};fmt.Print(x)};fmt.Println()", true},
	} {
		p := checked(t, "package main\nimport \"fmt\"\nfunc main(){s:=\"x\";a:=[]string{s};_=len(a);"+tc.body+"}")
		out := Emit(p)
		if len(out.Refusals) > 0 {
			t.Error(tc.body, out.Refusals)
			continue
		}
		text := out.Files[0].Rust
		if strings.Contains(text, ".flush()") != tc.needed || strings.Contains(text, "use std::io::") != tc.needed {
			t.Errorf("wrong flush for %s", tc.body)
		}
	}
}
