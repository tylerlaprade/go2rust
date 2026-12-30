package plain

import (
	"strings"
	"testing"
)

func TestSharedBacking(t *testing.T) {
	p := checked(t, `package main
import "fmt"
func main(){a:=make([]int,1,3); b:=a[0:3]; p:=&b[0]; a=append(a,9); *p=7;fmt.Println(b[1],cap(a),p==&a[0])}`)
	out := Emit(p, []string{"example"})
	if len(out.Refusals) > 0 {
		t.Fatal(out.Refusals)
	}
	for _, want := range []string{"Rc<[Cell<isize>]>", "a.view(", "a.append(", "a.capacity()", "b.pointer("} {
		if !strings.Contains(out.Files[0].Rust, want) {
			t.Errorf("missing %s in %s", want, out.Files[0].Rust)
		}
	}
}

func TestEmptyGrowthNeedsCompilerChoice(t *testing.T) {
	p := checked(t, `package main
import "fmt"
func main(){a:=make([]int,0,1); a=append(a,2,3);fmt.Println(cap(a))}`)
	if len(Check(p)) == 0 {
		t.Fatal("stack growth may change observable capacity")
	}
}
