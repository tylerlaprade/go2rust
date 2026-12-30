package plain

import (
	"strings"
	"testing"
)

func TestRandomStart(t *testing.T) {
	p := checked(t, `package main
import ("fmt";"math/rand")
func add(prices map[string]uint)uint{var n uint; for _,price:=range prices{if price>5{return price};n+=price};return n}
func main(){m:=map[string]uint{"x":3};for i:=0;i<3;i++{fmt.Println(add(m),rand.Intn(1))}}`)
	out := Emit(p)
	if len(out.Refusals) != 0 {
		t.Fatal(out.Refusals)
	}
	rust := rendered(out)
	for _, want := range []string{"&HashMap<String, usize>", "entries(prices)", "add(&m)", "fastrand::isize(0..1)", ".cycle().skip(", "fastrand::usize(0..n)"} {
		if !strings.Contains(rust, want) {
			t.Errorf("missing %s in %s", want, rust)
		}
	}
}

func TestCollectionOwnership(t *testing.T) {
	for _, src := range []string{
		"func f(x map[string]int){delete(x,\"x\")};func main(){}",
		"func f(x map[string]int){x[\"x\"]=1};func main(){}",
		"func f(x [][]string){for _,row:=range x{row[0]=\"\"}};func main(){}",
		"func f(x []string)[]string{return x};func main(){}",
		"func f(x [][]string)[]string{return x[0]};func main(){}",
		"func main(){a:=[][]string{{\"a\"}}; a[0]=append(a[0],a[0][0])}",
		"func main(){a:=[][]int{{1},{2}};a[0]=append(a[1],3)}",
		"func main(){a:=[][]int{{1},{2}};a[0]=a[1]}",
		"func main(){a:=[][]int{{1},{2}};r:=a[0];r[0]=3}",
		"func main(){r:=[]string{\"a\"};a:=[][]string{};a=append(a,r)}",
		"func main(){r:=[]string{\"a\"};a:=[][]string{r};_ = len(a)}",
	} {
		p := checked(t, "package main\n"+src)
		if len(Check(p)) == 0 {
			t.Errorf("accepted alias in %s", src)
		}
	}
}

func TestFullMapWalk(t *testing.T) {
	p := checked(t, `package main
import "fmt"
func main(){weights:=map[string]int{"a":1,"b":2};for k,v:=range weights{fmt.Println(k,v)};for k:=range weights{fmt.Println(k)}}`)
	out := Emit(p)
	if len(out.Refusals) != 0 {
		t.Fatal(out.Refusals)
	}
	s := rendered(out)
	if !strings.Contains(s, "in &weights") || !strings.Contains(s, "in weights.keys()") || strings.Contains(s, "fn entries") {
		t.Fatal(s)
	}
}

func TestMapPicks(t *testing.T) {
	for _, test := range []struct {
		body string
		pick bool
	}{
		{"if first==0{first=k}", true},
		{"first=k", true},
		{"first=k;break", true},
		{"first+=k", false},
		{"first=first+k", false},
		{"first++", false},
		{"if first < k{first=k}", false},
		{"if k < first{first=k}", false},
		{"if k < first{first=k+1}", true},
	} {
		p := checked(t, `package main
import "fmt"
func main(){first:=0;m:=map[int]int{1:1,2:2};for k:=range m{_ = k;`+test.body+`};fmt.Println(first)}`)
		out := Emit(p)
		if len(out.Refusals) != 0 {
			t.Fatal(out.Refusals)
		}
		if strings.Contains(rendered(out), "fn entries") != test.pick {
			t.Errorf("unexpected traversal for %s", test.body)
		}
	}
}

func TestSeededDrawIsNotAnOpenChoice(t *testing.T) {
	p := checked(t, `package main
import ("fmt";"math/rand")
func main(){ r:=rand.New(rand.NewSource(1));fmt.Println(r.Intn(3)) }`)
	if len(Emit(p).Refusals) == 0 {
		t.Fatal("discarded the seed")
	}
}

func TestMembershipSets(t *testing.T) {
	for _, tc := range []struct {
		body string
		set  bool
	}{
		{"_,ok:=m[n];if !ok{m[n]=true;fmt.Println(n)}", true},
		{"_,ok:=m[n];if !ok{m[n]=false;fmt.Println(n)}", false},
		{"_,ok:=m[n];if !ok{m[n]=true;fmt.Println(m[n])}", false},
		{"_,ok:=m[n];if !ok{m[n]=true;fmt.Println(n)};m[0]=false", false},
	} {
		p := checked(t, "package main\nimport \"fmt\"\nfunc main(){m:=map[int]bool{};n:=1;"+tc.body+"}")
		out := Emit(p)
		if len(out.Refusals) > 0 {
			t.Fatal(out.Refusals)
		}
		text := out.Files[0].Rust
		if strings.Contains(text, "if m.insert(n)") != tc.set || strings.Contains(text, "use std::collections::HashSet;") != tc.set {
			t.Errorf("wrong storage for %s: %s", tc.body, text)
		}
	}
}
