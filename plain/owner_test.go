package plain

import (
	"strings"
	"testing"
)

func TestAListReplacedByANewOne(t *testing.T) {
	const program = "package main\nimport \"fmt\"\nfunc next(a [][]int)[][]int{b:=make([][]int,len(a));return b}\nfunc more(a []int)[]int{b:=make([]int,len(a));return b}\nfunc main(){g:=next([][]int{{1}});v:=more([]int{1,2});"
	for code, want := range map[string]string{
		"g=next(g)":                        "g = next(&g);",
		"for i:=0;i<3;i++{g=next(g)}":      "g = next(&g);",
		"v=more(v)":                        "v = more(&v);",
		"for i:=0;i<len(v);i++{v=more(v)}": "v = more(&v);",
	} {
		if text := oneLine(t, program+code+";fmt.Println(len(g),len(v))}"); !strings.Contains(text, want) {
			t.Errorf("%s: no %s in %s", code, want, text)
		}
	}
	for _, code := range []string{
		"for _,r:=range g{g=next(g);fmt.Println(len(r))}",
		"for _,n:=range g[0]{g=next(g);fmt.Println(n)}",
		"w:=v[:1];v=more(v);fmt.Println(w[0])",
		"g=[][]int{}",
		"h:=g;g=next(g);fmt.Println(len(h))",
	} {
		if len(Check(checked(t, program+code+";fmt.Println(len(g),len(v))}"))) == 0 {
			t.Errorf("accepted %s", code)
		}
	}
	if len(Check(checked(t, "package main\nfunc more(a []int)[]int{b:=make([]int,len(a));return b}\nfunc use(a []int){a=more(a);print(len(a))}\nfunc main(){use([]int{1})}"))) == 0 {
		t.Error("accepted a borrowed list replaced")
	}
}
