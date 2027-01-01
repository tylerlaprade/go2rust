package plain

import (
	"strings"
	"testing"
)

func TestStringChains(t *testing.T) {
	p := checked(t, `package main
import "fmt"
func main(){
 type Link struct{first,last,blank string}
 link:=Link{first:"a",last:"b"}
 result:=link.first+"-"+link.last
 if link.last!=""{result=result+" + "+link.last}
 msg:="note"
 fmt.Println(msg,result,link.blank)
}`)
	out := Emit(p)
	if len(out.Refusals) > 0 {
		t.Fatal(out.Refusals)
	}
	text := out.Files[0].Rust
	for _, avoid := range []string{".clone()", ".as_str()", "let link:", "let msg:", "let mut result:", "pub ", "unused_assignments", "assign_op_pattern", "comparison_to_empty"} {
		if strings.Contains(text, avoid) {
			t.Errorf("unexpected %s", avoid)
		}
	}
	for _, want := range []string{"#[derive(Clone, Default, PartialEq)]", "!link.last.is_empty()", `result = result + " + " + &link.last`, `let mut result = link.first + "-" + &link.last`} {
		if !strings.Contains(text, want) {
			t.Errorf("missing %s in %s", want, text)
		}
	}
}

func TestTextGrowsInPlace(t *testing.T) {
	for _, test := range []struct{ name, body, want, avoid string }{
		{"fixed text", `s:="a";s+="b";fmt.Println(s)`, `s += "b";`, "clone"},
		{"itself first", `s:="a";s=s+"b";fmt.Println(s)`, `s += "b";`, "s = s"},
		{"a variable", `s,x:="a",f("x");s+=x;fmt.Println(s,x)`, `s += &x;`, "clone"},
		{"a field", `p:=pair{f("a"),f("b")};p.a+=p.b;fmt.Println(p.a,p.b)`, `p.a += &p.b;`, "clone"},
		{"an element", `w:=[]string{"a"};for i:=range w{w[i]+="b"};fmt.Println(w[0])`, `w[i] += "b";`, "clone"},
		{"several parts", `s,x:="a",f("x");s+=x+"b";fmt.Println(s,x)`, `s = s + &x + "b";`, "clone"},
		{"parts with a number", `s,n:="a",len(f("x"));s+="b"+strconv.Itoa(n)+"c";fmt.Println(s,n)`, `s += &format!(`, "clone"},
		{"itself twice", `s:="a";s+=s;fmt.Println(s)`, `s = `, "s += "},
		{"itself inside a call", `s:="a";s+=f(s);fmt.Println(s)`, `let value1 = f(&s);`, "clone"},
	} {
		t.Run(test.name, func(t *testing.T) {
			text := joinedText(t, test.body)
			if !strings.Contains(text, test.want) || strings.Contains(text, test.avoid) {
				t.Errorf("want %q without %q in %s", test.want, test.avoid, text)
			}
		})
	}
}

func TestNumbersJoinTextInOneFormat(t *testing.T) {
	for _, test := range []struct{ name, body, want string }{
		{"kept", `n:=len(f("x"))-3;s:="item "+strconv.Itoa(n)+": {"+f("y");fmt.Println(s)`, `format!("item {n}: {{{}", f(`},
		{"printed", `n:=len(f("x"))-3;fmt.Println("item "+strconv.Itoa(n),n)`, `println!("item {n} {n}")`},
		{"grouped", `n:=len(f("x"))-3;fmt.Println("a"+("b"+strconv.Itoa(n)))`, `println!("ab{n}")`},
		{"no number", `x:=f("x");s:="a"+x;fmt.Println(s,x)`, `"a".to_string() + &x`},
		{"a call beside a field", `p:=pair{f("a"),f("b")};s:=p.a+f("c")+strconv.Itoa(1);fmt.Println(s,p.a)`, `p.a.clone() + `},
	} {
		t.Run(test.name, func(t *testing.T) {
			if text := joinedText(t, test.body); !strings.Contains(text, test.want) {
				t.Errorf("want %q in %s", test.want, text)
			}
		})
	}
}

func joinedText(t *testing.T, body string) string {
	t.Helper()
	out := Emit(checked(t, "package main\nimport (\"fmt\";\"strconv\")\ntype pair struct{a,b string}\nfunc f(s string) string{return \"<\"+s}\nfunc main(){_=strconv.Itoa(1);"+body+"}"))
	if len(out.Refusals) > 0 {
		t.Fatal(out.Refusals)
	}
	return out.Files[0].Rust
}
