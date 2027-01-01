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

func TestNilRecordPointerCrashes(t *testing.T) {
	p := checked(t, `package main
type Pair struct{ X int }
func main(){ a:=Pair{1};p:=&a; p=nil; p.X++ }`)
	out := Emit(p)
	if len(out.Refusals) > 0 {
		t.Fatal(out.Refusals)
	}
	if text := out.Files[0].Rust; !strings.Contains(text, "p = None") || !strings.Contains(text, "p.as_ref().unwrap().x.set(") {
		t.Error(text)
	}
}

func TestRecordsDeriveClone(t *testing.T) {
	const pair = `package main
import "fmt"
type Pair struct{ X, Y int }
`
	for source, want := range map[string]string{
		`func main() { a := Pair{1, 2}; fmt.Println(a.X, a.Y) }`:                                 "#[derive(Clone, Copy, Default, PartialEq)]\nstruct Pair",
		`func main() { a := Pair{1, 2}; p := &a; b := a; p.X = 3; fmt.Println(a.X, b.X) }`:       "#[derive(Clone, Default, PartialEq)]\nstruct Pair",
		`func main() { a := Pair{1, 2}; x := &a.X; b := a; *x = 3; fmt.Println(a.X, b.X, a.Y) }`: "impl Clone for Pair",
	} {
		out := Emit(checked(t, pair+source))
		if len(out.Refusals) > 0 {
			t.Errorf("%s: %v", source, out.Refusals)
			continue
		}
		rust := out.Files[0].Rust
		byHand := strings.Contains(rust, "impl Clone")
		if !strings.Contains(rust, want) || byHand != strings.HasPrefix(want, "impl") {
			t.Errorf("%s lacks %q:\n%s", source, want, rust)
		}
	}
}
