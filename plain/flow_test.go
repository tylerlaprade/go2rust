package plain

import (
	"slices"
	"strings"
	"testing"
)

func TestCaseMappingFollowsCallArguments(t *testing.T) {
	for _, test := range []struct {
		body, helper string
		ok           bool
	}{
		{`fmt.Println(upper("Good"), "Grüße")`, "", true},
		{`fmt.Println(upper("Grüße"))`, "", false},
		{`x:="Good"; if false{x="Ω"};fmt.Println(upper(x))`, "", false},
		{`items:=[]string{"a","b"}; items[1]="ß"; for _,s:=range items{fmt.Println(upper(s))}`, "", false},
		{`items:=[]string{"a","b"}; add(&items,"ß"); for _,s:=range items{fmt.Println(upper(s))}`, `func add(items *[]string,s string){*items=append(*items,s)}`, false},
		{`items:=[]string{"a","b"}; for i:=range items{change(&items[i])}; for _,s:=range items{fmt.Println(upper(s))}`, `func change(s *string){*s="ß"}`, false},
		{`items:=[]string{"a","b"}; set(items); for _,s:=range items{fmt.Println(upper(s))}`, `func set(items []string){items[0]="ß"}`, false},
		{`for _,s:=range []string{"Hi","Bye"}{fmt.Println(upper(s))}`, "", true},
	} {
		p := checked(t, `package main
import ("strings"; "fmt")
func upper(x string)string{return strings.ToUpper(x)}
`+test.helper+`
func main(){`+test.body+`}`)
		out := Emit(p)
		if test.ok {
			if len(out.Files) != 1 || !strings.Contains(out.Files[0].Rust, ".to_ascii_uppercase()") {
				t.Errorf("refused %s: %v", test.body, out.Refusals)
			}
		} else if len(out.Refusals) == 0 || !slices.ContainsFunc(out.Refusals, func(r Refusal) bool { return strings.Contains(r.Reason, "ASCII") }) {
			t.Errorf("missing reason for %s: %v", test.body, out.Refusals)
		}
	}
}
