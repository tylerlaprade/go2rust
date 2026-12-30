package plain

import (
	"strings"
	"testing"
)

func TestCountArguments(t *testing.T) {
	for _, tc := range []struct {
		use, call string
		count     bool
	}{
		{"fmt.Println(a[i],i==0)", "fill(a,2);fill(a,len(a))", true},
		{"fmt.Println(a[i])", "fill(a,-1)", false},
		{"fmt.Println(a[i])", "fill(a,2);fill(a,-2)", false},
		{"fmt.Println(i-1)", "fill(a,len(a))", false},
		{"m--", "fill(a,2)", false},
	} {
		p := checked(t, "package main\nimport \"fmt\"\nfunc fill(a []bool,m int){for i:=0;i<m;i++{"+tc.use+"}}\nfunc main(){a:=[]bool{true,false};"+tc.call+";fmt.Println(1)}")
		out := Emit(p)
		if len(out.Refusals) > 0 {
			t.Fatal(out.Refusals)
		}
		text := out.Files[0].Rust
		if strings.Contains(text, "m: usize") != tc.count || tc.count && !strings.Contains(text, "a[i]") {
			t.Errorf("wrong count for %s: %s", tc.call, text)
		}
	}
}

func TestCollectionShapes(t *testing.T) {
	p := checked(t, `package main
import "fmt"
func rows(n int)[][]int{
 data:=[][]int{}
 for i:=0;i<n;i++{data=append(data,[]int{})}
 return data
}
func main(){
 a:=rows(3)
 for _,row:=range a {for i,n:=range row{fmt.Println(i+1,n)}}
}`)
	out := Emit(p)
	if len(out.Refusals) > 0 {
		t.Fatal(out.Refusals)
	}
	text := out.Files[0].Rust
	for _, part := range []string{"n: usize", "vec![vec![]; n]", "(i, &n) in row.iter().enumerate()"} {
		if !strings.Contains(text, part) {
			t.Errorf("missing %s: %s", part, text)
		}
	}
}

func TestFillCreatedRows(t *testing.T) {
	p := checked(t, `package main
import "fmt"
func rows(n int)[][]int{
 a:=[][]int{}
 for i:=0;i<n;i++{a=append(a,[]int{})}
 for row:=0;row<n;row++{a[row]=append(a[row],1)}
 return a
}
func main(){a:=rows(2);fmt.Println(a[0][0])}`)
	out := Emit(p)
	if len(out.Refusals) > 0 {
		t.Fatal(out.Refusals)
	}
	text := out.Files[0].Rust
	if !strings.Contains(text, "for row in &mut a") || !strings.Contains(text, "row.push(") || strings.Contains(text, "useless_vec") || strings.Contains(text, "unconditional_panic") {
		t.Fatal(text)
	}
}
