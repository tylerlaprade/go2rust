package plain

import (
	"strings"
	"testing"
)

func TestPlainSource(t *testing.T) {
	for _, test := range []struct{ body, want string }{
		{"name:=1; fmt.Println(name)", `println!("{name}")`},
		{"n:=2; n<<=1; fmt.Println(n)", "let mut n"},
		{"xs:=[]string{\"one\"}; for _,word:=range xs{fmt.Println(word)}", "for word in &xs"},
		{"for _,s:=range []string{\"one\",\"two\"}{fmt.Println(s)}", `for s in ["one", "two"]`},
		{"list:=[]int{0}; if len(list)>0 {fmt.Println(list[0])}", "if !list.is_empty()"},
		{"xs:=[]int{1};fmt.Println(len(xs)>2)", "xs.len() > 2"},
		{"xs:=[]int{1};fmt.Println(len(xs)-2)", "xs.len() as isize"},
		{"n:=int8(-128); d:=int8(-1); fmt.Println(n/d)", "n.wrapping_div(d)"},
		{"xs:=map[int]int{};fmt.Println(xs[1])", ".get(&1isize).copied().unwrap_or_default()"},
	} {
		t.Run(test.body, func(t *testing.T) {
			p := checked(t, "package main\nimport \"fmt\"\nfunc main(){"+test.body+"}")
			got := Emit(p, []string{"example"})
			if len(got.Refusals) > 0 {
				t.Fatal(got.Refusals)
			}
			if text := got.Files[0].Rust; !strings.Contains(text, test.want) {
				t.Errorf("want %q in %s", test.want, text)
			}
		})
	}
}

func TestRefusalReturnsNoPartialFiles(t *testing.T) {
	p := checked(t, `package main
import "net"
func main(){net.ParseIP("a");net.ParseIP("b")}`)
	result := Emit(p, []string{"example"})
	if len(result.Files) != 0 || len(result.Refusals) != 3 || result.Refusals[1].Position.Column >= result.Refusals[2].Position.Column {
		t.Fatalf("%+v", result)
	}
}
