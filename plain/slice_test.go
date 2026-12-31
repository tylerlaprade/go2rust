package plain

import (
	"os"
	"path/filepath"
	"regexp"
	"runtime"
	"slices"
	"strconv"
	"strings"
	"testing"
)

func TestSharedBacking(t *testing.T) {
	p := checked(t, `package main
import "fmt"
func main(){a:=make([]int,1,3); b:=a[0:3]; p:=&b[0]; a=append(a,9); *p=7;fmt.Println(b[1],cap(a),p==&a[0])}`)
	out := Emit(p)
	if len(out.Refusals) > 0 {
		t.Fatal(out.Refusals)
	}
	for _, want := range []string{"Rc<[Cell<isize>]>", "a.view(", "a.append(", "a.capacity()", "b.pointer("} {
		if !strings.Contains(rendered(out), want) {
			t.Errorf("missing %s in %s", want, rendered(out))
		}
	}
}

func TestEmptyGrowthNeedsCompilerChoice(t *testing.T) {
	p := checked(t, `package main
import "fmt"
func main(){a:=make([]int,0,1); a=append(a,2,3);p:=&a[0];fmt.Println(cap(a),*p)}`)
	if len(Check(p)) == 0 {
		t.Fatal("stack growth may change observable capacity")
	}
}

func TestCapacityAloneSharesNothing(t *testing.T) {
	p := checked(t, `package main
import "fmt"
func main(){a:=[]int{1}; a=append(a,2);fmt.Println(cap(a))}`)
	if whys := Check(p); len(whys) != 1 || !strings.Contains(whys[0], "no rule covers this cap") {
		t.Fatal(whys)
	}
}

func TestGrowthSizesMatchGo(t *testing.T) {
	src, err := os.ReadFile(filepath.Join(runtime.GOROOT(), "src", "internal", "runtime", "gc", "sizeclasses.go"))
	if err != nil {
		t.Fatal(err)
	}
	numbers := func(text, start, end string) []int {
		_, text, ok := strings.Cut(text, start)
		text, _, closed := strings.Cut(text, end)
		if !ok || !closed {
			t.Fatalf("missing table %q", start)
		}
		var values []int
		for _, s := range regexp.MustCompile("[0-9]+").FindAllString(text, -1) {
			n, err := strconv.Atoi(s)
			if err != nil {
				t.Fatal(err)
			}
			values = append(values, n)
		}
		return values
	}
	sizes := numbers(string(src), "var SizeClassToSize = [NumSizeClasses]uint16{", "}")
	got := numbers(sliceGrowth, "const SIZES: &[usize] = &[", "]")
	want := sizes[1:]
	for i := range want {
		want[i] /= 8
	}
	if !slices.Equal(got, want) {
		t.Fatalf("got %v, want %v", got, want)
	}
}
