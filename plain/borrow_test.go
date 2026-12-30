package plain

import (
	"strings"
	"testing"
)

func TestSeparateBorrowers(t *testing.T) {
	p := checked(t, `package main
import "fmt"
func head(a []int)int{return a[0]}
func first(a []int)int{return head(a)}
func main(){x:=[]int{2}; y:=[]int{3}; p:=&y[0];*p=4;fmt.Println(first(x),first(y))}
`)
	out := Emit(p)
	if len(out.Refusals) > 0 {
		t.Fatal(out.Refusals)
	}
	text := out.Files[0].Rust
	for _, want := range []string{"a: &[isize]", "head(a)", "first(&x)", "vec![", "IntSlice::from"} {
		if !strings.Contains(text, want) {
			t.Errorf("missing %q in %s", want, text)
		}
	}
}

func TestReadOnlyParameter(t *testing.T) {
	p := checked(t, `package main
func set(a []int){a[0]=1}
func main(){a:=[]int{2};set(a)}`)
	if len(Check(p)) == 0 {
		t.Fatal("a mutable argument needs a different loan")
	}
}

func TestLoopOwnsOnlyChangedText(t *testing.T) {
	p := checked(t, `package main
import "fmt"
func show(a []string){for _,s:=range a{s+="?";fmt.Println(s)}}
func main(){a:=[]string{"a","b"};show(a);fmt.Println(a[0])}`)
	out := Emit(p)
	if len(out.Refusals) > 0 {
		t.Fatal(out.Refusals)
	}
	text := out.Files[0].Rust
	if strings.Contains(text, ".cloned()") || !strings.Contains(text, "let mut s = s.clone()") {
		t.Fatal(text)
	}
}
