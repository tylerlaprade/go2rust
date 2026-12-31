package plain

import (
	"strings"
	"testing"
)

func TestAliasSurvivesReplacement(t *testing.T) {
	p := checked(t, `package main
import "fmt"
type Pair struct{ X,Y int }
func main(){ a:=Pair{1,2};p:=&a; x:=&p.X; copy:=a; *p=Pair{3,4}; *x++; fmt.Println(copy.X,a.X,x==&p.X) }`)
	out := Emit(p)
	if len(out.Refusals) > 0 {
		t.Fatal(out.Refusals)
	}
	text := out.Files[0].Rust
	for _, want := range []string{"Rc::new(Pair", "Rc<Cell<isize>>", "y: Cell<isize>", "self.x.set(", "Rc::ptr_eq("} {
		if !strings.Contains(text, want) {
			t.Errorf("missing %s in %s", want, text)
		}
	}
}

func TestRejectNilRecordPointer(t *testing.T) {
	p := checked(t, `package main
type Pair struct{ X int }
func main(){ a:=Pair{1};p:=&a; p=nil; p.X++ }`)
	if out := Emit(p); len(out.Refusals) == 0 {
		t.Fatal("nil pointer needs another representation")
	}
}
