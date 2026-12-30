package plain

import (
	"strings"
	"testing"
)

func TestCaseMappingFollowsCallArguments(t *testing.T) {
	for _, test := range []struct {
		body string
		ok   bool
	}{
		{`fmt.Println(upper("Good"), "Grüße")`, true},
		{`fmt.Println(upper("Grüße"))`, false},
		{`x:="Good"; if false{x="Ω"};fmt.Println(upper(x))`, false},
		{`items:=[]string{"a","b"}; items[1]="ß"; for _,s:=range items{fmt.Println(upper(s))}`, false},
		{`for _,s:=range []string{"Hi","Bye"}{fmt.Println(upper(s))}`, true},
	} {
		p := checked(t, `package main
import ("strings"; "fmt")
func upper(x string)string{return strings.ToUpper(x)}
func main(){`+test.body+`}`)
		out := Emit(p, []string{"example"})
		if test.ok {
			if len(out.Files) != 1 || !strings.Contains(out.Files[0].Rust, ".to_ascii_uppercase()") {
				t.Errorf("refused %s: %v", test.body, out.Refusals)
			}
		} else if len(out.Refusals) == 0 || !strings.Contains(out.Refusals[0].Reason, "ASCII") {
			t.Errorf("missing reason for %s: %v", test.body, out.Refusals)
		}
	}
}
