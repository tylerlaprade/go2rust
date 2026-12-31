package plain

import (
	"strings"
	"testing"
)

func TestShortValues(t *testing.T) {
	p := checked(t, `package main
import("fmt";"os";"errors";"strconv")
func main(){
 n:=len(os.Args)
 a:=make([]int,1,n)
 b:=a[:n]
 p:=&b[0]
 a=append(a,7)
 *p=8
 fmt.Println(b[n-1],p==&a[0])
 x,err:=strconv.Atoi("9")
 if err!=nil{fmt.Println(err,errors.Is(err,strconv.ErrRange));os.Exit(2)}
 fmt.Println(x)
}`)
	out := Emit(p)
	if len(out.Refusals) != 0 {
		t.Fatal(out.Refusals)
	}
	s := rendered(out)
	for _, want := range []string{"let mut a = IntSlice::new", "let b = a.view", "let p = b.pointer", "a.append([7])", "p.set(8)", "n - 1)", "let (x, err) = atoi", "is_failure(err, &out_of_range())", "exit(2)"} {
		if !strings.Contains(s, want) {
			t.Errorf("missing %q", want)
		}
	}
	for _, avoid := range []string{"const SIZES", "#![allow("} {
		if strings.Contains(s, avoid) {
			t.Errorf("unnecessary %q in %s", avoid, strings.SplitN(s, "fn main", 2)[0])
		}
	}
	if strings.Count(s, "impl IntSlice {") != 1 || strings.Index(s, "struct IntSlice") > strings.Index(s, "impl IntSlice") {
		t.Error("shared slice methods out of order")
	}
}

func TestSharedGrowthIsObservable(t *testing.T) {
	for _, use := range []string{"b:=a;fmt.Println(cap(a),b[0])", "b:=a[:3];fmt.Println(b[2])", "p:=&a[0];a=append(a,3);fmt.Println(p==&a[0])"} {
		p := checked(t, "package main\nimport \"fmt\"\nfunc main(){a:=[]int{1};a=append(a,2);"+use+"}")
		out := Emit(p)
		if len(out.Refusals) != 0 || !strings.Contains(rendered(out), "const SIZES") {
			t.Errorf("missing size classes for %s: %v", use, out.Refusals)
		}
	}
}
