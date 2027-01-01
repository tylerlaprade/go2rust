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

func TestFreshListsInSeparateResults(t *testing.T) {
	text := oneLine(t, `package main
import "fmt"
func pair() ([]int,[]string) {var a []int; var b []string; a=append(a,1); b=append(b,"z");return a,b}
func main(){a,b:=pair();fmt.Println(a[0],b[0])}`)
	if !strings.Contains(text, "(a, b)") || strings.Contains(text, "a.clone()") {
		t.Fatal(text)
	}
}

func TestSeparateListResultsNeedSeparateStorage(t *testing.T) {
	for _, source := range []string{
		`func pair()([]int,[]int){x:=[]int{1};return x,x}`,
		`func pair(x []int)([]int,[]int){var y []int;return x,y}`,
		`func pair()([]int,[]int){x:=[]int{1};y:=x[:];return x,y}`,
		`func pair()([]int,[]int){x:=[]int{1};y:=[]int{2};f:=func(){x[0]=2};defer f();return x,y}`,
		`func pair()(x,y []int){x=[]int{1};defer func(){x[0]=2}();return}`,
		`func pair()(x,y []int){x=[]int{1};defer func(s []int){s[0]=2}(x);x=[]int{3};return}`,
		`func pair()([]int,[]int){x:=[]int{1};y:=[]int{2};_ = cap(x);return x,y}`,
		`func pair()([]int,[]int){var x,y []int;_ = x==nil;return x,y}`,
		`func pair()([]int,[]int){var x,y []int;v:=[]int{2};x=v;return x,y}`,
		`func pair()([][]int,[][]int){a:=[]int{1};x:=[][]int{a};y:=[][]int{a};return x,y}`,
		`func pair()([]int,[]int){var x,y []int;return x,y};func size(){x,_:=pair();_ = cap(x)}`,
	} {
		if out := Emit(checked(t, "package main;"+source+";func main(){}")); len(out.Refusals) == 0 {
			t.Errorf("accepted %s", source)
		}
	}
}
