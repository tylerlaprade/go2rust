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
	for _, avoid := range []string{".clone()", ".as_str()", "let link:", "let msg:", "let mut result:", "pub ", "PartialEq", "Clone", "unused_assignments", "assign_op_pattern", "comparison_to_empty"} {
		if strings.Contains(text, avoid) {
			t.Errorf("unexpected %s", avoid)
		}
	}
	for _, want := range []string{"#[derive(Default)]", "!link.last.is_empty()", `result = result + " + " + &link.last`, `let mut result = link.first + "-" + &link.last`} {
		if !strings.Contains(text, want) {
			t.Errorf("missing %s in %s", want, text)
		}
	}
}
